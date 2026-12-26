//! On-disk state under `$NVM_DIR`: installed versions and aliases.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub type Ver = (u64, u64, u64);
type Installed = Vec<(Ver, String)>;
type ListingCache = HashMap<(bool, bool), Installed>;

pub fn parse_ver(s: &str) -> Option<Ver> {
    let s = s.strip_prefix('v').unwrap_or(s);
    let mut it = s.splitn(3, '.');
    let a = it.next()?.parse().ok()?;
    let b = it.next()?.parse().ok()?;
    let c = it.next()?.parse().ok()?;
    Some((a, b, c))
}

/// Version without the `iojs-` flavour prefix.
pub fn bare(s: &str) -> &str {
    s.strip_prefix("iojs-").unwrap_or(s)
}

pub fn ensure_v(s: &str) -> String {
    if s.starts_with(|c: char| c.is_ascii_digit()) {
        format!("v{s}")
    } else {
        s.to_string()
    }
}

pub struct Store {
    pub dir: PathBuf,
    listing_cache_enabled: Cell<bool>,
    listing_cache: RefCell<ListingCache>,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            listing_cache_enabled: Cell::new(false),
            listing_cache: RefCell::new(HashMap::new()),
        }
    }

    /// A listing only reads installed versions; reuse scans while rendering its aliases.
    pub fn enable_listing_cache(&self) {
        self.listing_cache_enabled.set(true);
    }

    /// `nvm_version_path`: io.js under `versions/io.js`, node < 0.12 in the old layout (`$NVM_DIR/vX`).
    pub fn version_dir(&self, v: &str) -> PathBuf {
        if let Some(r) = v.strip_prefix("iojs-") {
            return self.dir.join("versions/io.js").join(r);
        }
        if parse_ver(v).is_some_and(|x| x < (0, 12, 0)) {
            return self.dir.join(v);
        }
        self.dir.join("versions/node").join(v)
    }

    /// Installed versions of every flavour, ascending (io.js entries are named `iojs-vX.Y.Z`).
    pub fn installed(&self) -> Vec<(Ver, String)> {
        self.installed_flavour(true, true)
    }

    /// Upstream's `nvm_ls` enumeration: node = old layout + `versions/node`, io.js = `versions/io.js`.
    /// Sorted numerically across flavours; one entry per number (`sort -u`, node wins).
    pub fn installed_flavour(&self, node: bool, iojs: bool) -> Vec<(Ver, String)> {
        if self.listing_cache_enabled.get() {
            if let Some(cached) = self.listing_cache.borrow().get(&(node, iojs)) {
                return cached.clone();
            }
        }
        let scan = |dir: PathBuf, prefix: &str, out: &mut Vec<(Ver, String)>| {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let Ok(n) = e.file_name().into_string() else {
                    continue;
                };
                if !e.file_type().is_ok_and(|t| t.is_dir()) {
                    continue; // upstream's `find -type d` ignores files and symlinks
                }
                if let Some(v) = parse_ver(&n).filter(|_| n.starts_with('v')) {
                    out.push((v, format!("{prefix}{n}")));
                }
            }
        };
        let mut out = vec![];
        if node {
            scan(self.dir.clone(), "", &mut out);
            scan(self.dir.join("versions/node"), "", &mut out);
        }
        if iojs {
            scan(self.dir.join("versions/io.js"), "iojs-", &mut out);
        }
        out.sort_by_key(|(v, n)| (*v, n.starts_with("iojs-")));
        out.dedup_by_key(|x| x.0);
        if self.listing_cache_enabled.get() {
            self.listing_cache
                .borrow_mut()
                .insert((node, iojs), out.clone());
        }
        out
    }

    /// Path of the first `node` on PATH that is not managed by nvm.
    pub fn system_node(&self) -> Option<PathBuf> {
        let path = std::env::var("PATH").unwrap_or_default();
        let clean = crate::pathedit::strip_path(&path, "/bin", &self.dir.to_string_lossy());
        clean
            .split(':')
            .map(|d| Path::new(d).join("node"))
            .find(|n| n.is_file())
    }

    pub fn system_bin(&self) -> Option<PathBuf> {
        self.system_node()
            .and_then(|p| p.parent().map(Path::to_path_buf))
    }

    /// Directory containing `node`/`npm` for `v` (resolves `"system"` via `PATH`).
    pub fn bin_dir(&self, v: &str) -> Option<PathBuf> {
        if v == "system" {
            self.system_bin()
        } else {
            Some(self.version_dir(v).join("bin"))
        }
    }

    pub fn system_version(&self) -> Option<String> {
        let n = self.system_node()?;
        let o = std::process::Command::new(n)
            .arg("--version")
            .output()
            .ok()?;
        Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
    }

    /// Versions with a verified cached tarball (`.cache/bin/node-vX-<os>-<arch>/<slug>.tar.xz`), ascending.
    pub fn cached(&self) -> Vec<(Ver, String)> {
        let mut out: Vec<(Ver, String)> = fs::read_dir(self.dir.join(".cache/bin"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().into_string().ok()?;
                if !e.path().join(format!("{n}.tar.xz")).is_file() {
                    return None;
                }
                let v = n.strip_prefix("node-")?.split('-').next()?.to_string();
                Some((parse_ver(&v)?, v))
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }

    pub fn is_installed(&self, v: &str) -> bool {
        if v == "system" {
            return self.system_node().is_some();
        }
        let p = self.version_dir(v).join("bin/node");
        fs::metadata(p).is_ok_and(|m| m.is_file())
    }

    pub fn alias_path(&self, name: &str) -> PathBuf {
        self.dir.join("alias").join(name)
    }

    /// Atomically write `content` to `path` via a sibling temp file + `rename`.
    fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("tmp");
        let tmp = parent.join(format!(".tmp-{fname}-{}", std::process::id()));
        if let Err(e) = fs::write(&tmp, content) {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        if let Err(e) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        Ok(())
    }

    pub fn write_alias(&self, name: &str, value: &str) -> std::io::Result<()> {
        Self::write_atomic(&self.alias_path(name), &format!("{value}\n"))
    }

    /// Atomically replace a symlink at `link` pointing to `target` via a sibling temp symlink + `rename`.
    #[cfg(unix)]
    pub fn symlink_atomic(target: &Path, link: &Path) -> std::io::Result<()> {
        let parent = link.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let fname = link.file_name().and_then(|n| n.to_str()).unwrap_or("link");
        let tmp = parent.join(format!(".tmp-{fname}-{}", std::process::id()));
        let _ = fs::remove_file(&tmp);
        std::os::unix::fs::symlink(target, &tmp)?;
        if let Err(e) = fs::rename(&tmp, link) {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        Ok(())
    }

    /// First non-blank, comment-stripped line of an alias file.
    pub fn read_alias(&self, name: &str) -> Option<String> {
        let s = fs::read_to_string(self.alias_path(name)).ok()?;
        s.lines()
            .map(|l| l.split('#').next().unwrap_or("").trim())
            .find(|l| !l.is_empty())
            .map(String::from)
    }

    /// Sorted top-level and `lts/*` alias names, skipping atomic-write `.tmp-*` files.
    pub fn alias_names(&self) -> Vec<String> {
        fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with(".tmp-") {
                    continue;
                }
                let full = if prefix.is_empty() {
                    n.clone()
                } else {
                    format!("{prefix}/{n}")
                };
                if e.path().is_dir() {
                    // upstream lists only top-level files and the `lts/` directory
                    if prefix.is_empty() && n == "lts" {
                        walk(&e.path(), &full, out);
                    }
                } else {
                    out.push(full);
                }
            }
        }
        let mut names = vec![];
        walk(&self.dir.join("alias"), "", &mut names);
        names.sort();
        names
    }

    /// §4.2. Returns Some(target) after >=1 hop (`∞` on cycle), None when no alias.
    pub fn lts_minus(&self, n: usize) -> Option<String> {
        let mut names: Vec<String> = fs::read_dir(self.dir.join("alias/lts"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n != "*" && !n.starts_with(".tmp-"))
            .collect();
        names.sort();
        names
            .len()
            .checked_sub(n + 1)
            .and_then(|i| names.get(i).cloned())
    }

    pub fn resolve_alias(&self, pattern: &str) -> Option<String> {
        if let Some(n) = pattern
            .strip_prefix("lts/-")
            .and_then(|n| n.parse::<usize>().ok())
        {
            let name = self.lts_minus(n)?;
            return self
                .read_alias(&format!("lts/{name}"))
                .map(|v| ensure_v(&v));
        }
        let mut seen = vec![pattern.to_string()];
        let mut cur = pattern.to_string();
        while let Some(next) = self.read_alias(&cur) {
            if seen.contains(&next) {
                return Some("∞".into());
            }
            seen.push(next.clone());
            cur = next;
        }
        if cur == pattern {
            return None;
        }
        Some(if matches!(cur.as_str(), "iojs" | "iojs-" | "node") {
            cur
        } else {
            ensure_v(&cur)
        })
    }

    /// Installed versions matching a (partial) pattern like `20`, `v20.11`, `iojs-v3`, ascending.
    /// A bare number searches every flavour; an `iojs-` pattern only io.js.
    pub fn matching(&self, pat: &str) -> Vec<String> {
        let (iojs_only, pat) = match pat.strip_prefix("iojs-") {
            Some(r) => (true, r),
            None => (false, pat),
        };
        let pat = pat.strip_prefix('v').unwrap_or(pat).trim_end_matches('.');
        let pfx = format!("{pat}.");
        self.installed_flavour(!iojs_only, true)
            .into_iter()
            .map(|x| x.1)
            .filter(|n| {
                let b = &bare(n)[1..];
                pat.is_empty() || b.starts_with(&pfx) || b == pat
            })
            .collect()
    }

    /// Highest installed version matching a (partial) pattern.
    pub fn match_partial(&self, pat: &str) -> Option<String> {
        self.matching(pat).pop()
    }

    /// §4.3 `nvm_version`: Ok(resolved) or Err("N/A" | "∞").
    pub fn version(&self, pattern: &str) -> Result<String, &'static str> {
        let mut seen = Vec::new();
        self.version_inner(pattern, &mut seen)
    }

    fn version_inner(&self, pattern: &str, seen: &mut Vec<String>) -> Result<String, &'static str> {
        if pattern.is_empty() || pattern == "current" {
            return Ok(self.current());
        }
        if seen.iter().any(|s| s == pattern) {
            return Err("∞");
        }
        seen.push(pattern.to_string());
        let pattern = match pattern {
            // upstream's `nvm_version` maps `node` to `stable` before any alias lookup
            "node" | "node-" | "stable" => return self.stable_or_unstable(true, seen),
            "unstable" => return self.stable_or_unstable(false, seen),
            "iojs" | "iojs-" => {
                return self
                    .installed_flavour(false, true)
                    .pop()
                    .map(|x| x.1)
                    .ok_or("N/A")
            }
            p => p,
        };
        if pattern.contains("..") {
            return Err("N/A");
        }
        if pattern == "system" {
            return if self.system_node().is_some() {
                Ok("system".into())
            } else {
                Err("N/A")
            };
        }
        let p = ensure_v(pattern);
        if pattern.starts_with("lts/-") {
            return match self.resolve_alias(pattern) {
                Some(t) => self.version_inner(&t, seen),
                None => Err("N/A"),
            };
        }
        if self.alias_path(pattern).is_file() {
            return self.version_via_alias(pattern, seen);
        }
        if parse_ver(&p).is_some() {
            // an exact `vX.Y.Z` is node first, else the io.js build of that number
            if self.is_installed(&p) {
                return Ok(p);
            }
            let io = format!("iojs-{p}");
            if self.is_installed(&io) {
                return Ok(io);
            }
        }
        self.match_partial(&p).ok_or("N/A")
    }

    fn version_via_alias(
        &self,
        name: &str,
        seen: &mut Vec<String>,
    ) -> Result<String, &'static str> {
        match self.resolve_alias(name) {
            Some(t) if t == "∞" => Err("∞"),
            Some(t) if t == "system" => {
                if self.system_node().is_some() {
                    Ok(t)
                } else {
                    Err("N/A")
                }
            }
            Some(t) => self.version_inner(&t, seen),
            None => Err("N/A"),
        }
    }

    /// `major.minor` of the implicit `stable` (newest line with an even 0.x minor or major >= 1) or
    /// `unstable` (newest odd 0.x minor) alias, over installed node versions.
    pub fn implicit_minor(&self, stable: bool) -> Option<(u64, u64)> {
        self.installed_flavour(true, false)
            .into_iter()
            .rev()
            .map(|((maj, min, _), _)| (maj, min))
            .find(|&(maj, min)| (maj >= 1 || min % 2 == 0) == stable)
    }

    /// `stable` / `unstable`: a user alias file of that name wins, else the implicit alias.
    fn stable_or_unstable(
        &self,
        stable: bool,
        seen: &mut Vec<String>,
    ) -> Result<String, &'static str> {
        let name = if stable { "stable" } else { "unstable" };
        if self.alias_path(name).is_file() {
            if seen.last().map(String::as_str) != Some(name) {
                if seen.iter().any(|s| s == name) {
                    return Err("∞");
                }
                seen.push(name.to_string());
            }
            return self.version_via_alias(name, seen);
        }
        let (maj, min) = self.implicit_minor(stable).ok_or("N/A")?;
        self.match_partial(&format!("{maj}.{min}")).ok_or("N/A")
    }

    pub fn current(&self) -> String {
        self.ls_current(&std::env::var("PATH").unwrap_or_default())
    }

    pub fn ls_current(&self, path_env: &str) -> String {
        for d in path_env.split(':') {
            let node = Path::new(d).join("node");
            if node.is_file() {
                let Ok(rest) = Path::new(d).strip_prefix(&self.dir) else {
                    return "system".into();
                };
                let parts: Vec<String> = rest
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                return match parts.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                    ["versions", "io.js", v, ..] => format!("iojs-{v}"),
                    ["versions", _, v, ..] => v.to_string(),
                    [v, ..] => v.to_string(),
                    [] => "system".into(),
                };
            }
        }
        "none".into()
    }

    pub fn npm_version(&self, v: &str) -> Option<String> {
        let s = fs::read_to_string(
            self.version_dir(v)
                .join("lib/node_modules/npm/package.json"),
        )
        .ok()?;
        let i = s.find("\"version\"")?;
        let rest = &s[i + 9..];
        let a = rest.find('"')? + 1;
        let b = rest[a..].find('"')?;
        Some(rest[a..a + b].to_string())
    }
}

/// §4.7 parse `.nvmrc` content: the single bare line, or Err(stripped lines).
pub fn parse_nvmrc(content: &str) -> Result<String, String> {
    let lines: Vec<&str> = content
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .collect();
    let mut bare = vec![];
    let mut keys: Vec<&str> = vec![];
    for l in &lines {
        match l.split_once('=') {
            Some((k, _)) if !k.is_empty() => {
                if *k == *"node" || keys.contains(&k) {
                    return Err(lines.join("\n"));
                }
                keys.push(k);
            }
            _ => bare.push(*l),
        }
    }
    if bare.len() == 1 {
        Ok(bare[0].to_string())
    } else {
        Err(lines.join("\n"))
    }
}

pub fn find_nvmrc(start: &Path) -> Option<PathBuf> {
    let mut d = Some(start);
    while let Some(p) = d {
        let f = p.join(".nvmrc");
        if f.is_file() {
            return Some(f);
        }
        d = p.parent();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> Store {
        let d = std::env::temp_dir().join(format!("nvmcore-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("alias/lts")).unwrap();
        for v in ["v18.20.8", "v20.1.0", "v20.11.1", "v22.12.0", "v22.2.0"] {
            let b = d.join("versions/node").join(v).join("bin");
            fs::create_dir_all(&b).unwrap();
            fs::write(b.join("node"), "").unwrap();
        }
        Store::new(d)
    }

    #[test]
    fn nvmrc_parsing() {
        assert_eq!(parse_nvmrc("20\n").unwrap(), "20");
        assert_eq!(parse_nvmrc("# c\nlts/iron # t\n").unwrap(), "lts/iron");
        assert_eq!(parse_nvmrc("foo=bar\n20\n").unwrap(), "20");
        assert!(parse_nvmrc("node=1\n20\n").is_err());
        assert!(parse_nvmrc("a=1\na=2\n20\n").is_err());
        assert!(parse_nvmrc("20\n22\n").is_err());
        assert!(parse_nvmrc("").is_err());
        assert_eq!(parse_nvmrc("=weird\n").unwrap(), "=weird");
    }

    #[test]
    fn partial_matching_is_numeric_and_prefix_safe() {
        let st = tmp("partial");
        assert_eq!(st.match_partial("2"), None, "2 must not match 20 or 22");
        assert_eq!(st.match_partial("20").as_deref(), Some("v20.11.1"));
        assert_eq!(st.match_partial("v22").as_deref(), Some("v22.12.0"));
        assert_eq!(st.match_partial("22.2").as_deref(), Some("v22.2.0"));
        assert_eq!(st.match_partial("20.1").as_deref(), Some("v20.1.0"));
        assert_eq!(st.version("node").as_deref(), Ok("v22.12.0"));
        assert_eq!(st.version("9"), Err("N/A"));
        let _ = fs::remove_dir_all(&st.dir);
    }

    #[test]
    fn alias_chains_and_cycles() {
        let st = tmp("alias");
        fs::write(st.dir.join("alias/a"), "b\n").unwrap();
        fs::write(st.dir.join("alias/b"), "20 # note\n").unwrap();
        fs::write(st.dir.join("alias/x"), "y\n").unwrap();
        fs::write(st.dir.join("alias/y"), "x\n").unwrap();
        assert_eq!(st.resolve_alias("a").as_deref(), Some("v20"));
        assert_eq!(st.version("a").as_deref(), Ok("v20.11.1"));
        assert_eq!(st.resolve_alias("x").as_deref(), Some("∞"));
        assert_eq!(st.version("x"), Err("∞"));
        assert_eq!(st.resolve_alias("nothing"), None);
        fs::write(st.dir.join("alias/lts/hydrogen"), "v18.20.8\n").unwrap();
        fs::write(st.dir.join("alias/lts/iron"), "v20.11.1\n").unwrap();
        assert_eq!(st.resolve_alias("lts/-1").as_deref(), Some("v18.20.8"));
        assert_eq!(st.version("lts/-1").as_deref(), Ok("v18.20.8"));

        // Normalized and stable->node cycles must return Err("∞") instead of overflowing stack.
        fs::write(st.dir.join("alias/v20"), "20\n").unwrap();
        assert_eq!(st.version("v20"), Err("∞"));
        fs::write(st.dir.join("alias/stable"), "node\n").unwrap();
        assert_eq!(st.version("stable"), Err("∞"));
        assert_eq!(st.version("node"), Err("∞"));
        fs::write(st.dir.join("alias/cyc_a"), "22\n").unwrap();
        fs::write(st.dir.join("alias/v22"), "cyc_a\n").unwrap();
        assert_eq!(st.version("cyc_a"), Err("∞"));

        let _ = fs::remove_dir_all(&st.dir);
    }

    #[test]
    fn cached_requires_verified_tarball_file() {
        let st = tmp("cached");
        let empty = st.dir.join(".cache/bin/node-v22.99.0-linux-arm64");
        let part_only = st.dir.join(".cache/bin/node-v22.98.0-linux-arm64");
        let complete = st.dir.join(".cache/bin/node-v22.12.0-linux-arm64");
        fs::create_dir_all(&empty).unwrap();
        fs::create_dir_all(&part_only).unwrap();
        fs::write(
            part_only.join("node-v22.98.0-linux-arm64.tar.xz.part"),
            b"x",
        )
        .unwrap();
        fs::create_dir_all(&complete).unwrap();
        fs::write(complete.join("node-v22.12.0-linux-arm64.tar.xz"), b"x").unwrap();
        assert_eq!(st.cached(), vec![((22, 12, 0), "v22.12.0".to_string())]);
        let _ = fs::remove_dir_all(&st.dir);
    }

    #[test]
    fn version_parsing() {
        assert_eq!(parse_ver("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_ver("1.2"), None);
        assert!(parse_ver("v10.0.0") > parse_ver("v9.9.9"));
        assert_eq!(ensure_v("20"), "v20");
        assert_eq!(ensure_v("lts/iron"), "lts/iron");
    }
}
