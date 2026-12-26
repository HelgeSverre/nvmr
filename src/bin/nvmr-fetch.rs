//! nvmr-fetch: HTTPS download, checksum, extraction (spec §6.1.1, §13.2).
//! Protocol with nvmr:
//!   nvmr-fetch get <url>                              body -> stdout; rc 4 on failure, 5 on 404
//!   nvmr-fetch install <mirror> <vX.Y.Z> <nvm_dir> [--dest=<dir>] [--source] [--offline] [--no-progress]
//!                                                    download + verify + extract; with --dest, move into place
#[path = "../sigpipe.rs"]
mod sigpipe;

use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Once;

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static IN_EXTRACT: AtomicBool = AtomicBool::new(false);
static CTRLC_INIT: Once = Once::new();

fn install_ctrlc_handler() {
    CTRLC_INIT.call_once(|| {
        let _ = ctrlc::set_handler(|| {
            INTERRUPTED.store(true, Ordering::SeqCst);
            // During download (not extracting), exit immediately so blocked socket reads abort
            // promptly while keeping the `.part` file intact for `Range:` resume. During
            // extraction, the main thread observes `INTERRUPTED` via `InterruptibleReader`,
            // stops creating files, cleans up `files/`, and exits 130 without a thread race.
            if !IN_EXTRACT.load(Ordering::SeqCst) {
                exit(130);
            }
        });
    });
}

struct InterruptibleReader<R> {
    inner: R,
}

impl<R: Read> Read for InterruptibleReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if INTERRUPTED.load(Ordering::Relaxed) {
            // Do not use ErrorKind::Interrupted: std::io::copy and tar retry EINTR in a loop.
            return Err(std::io::Error::other("interrupted"));
        }
        self.inner.read(buf)
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .http_status_as_error(false)
            .timeout_global(Some(std::time::Duration::from_secs(900)))
            .build(),
    )
}

fn arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "x86",
        "loongarch64" => "loong64",
        o => o,
    }
}

fn slug(ver: &str) -> String {
    let os = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let mut a = arch().to_string();
    if os == "darwin" && a == "arm64" && major(ver) < 16 {
        a = "x64".into();
    }
    if os == "linux" && Path::new("/etc/alpine-release").exists() {
        a.push_str("-musl");
    }
    format!("node-{ver}-{os}-{a}")
}

fn major(v: &str) -> u64 {
    v.trim_start_matches('v')
        .split('.')
        .next()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0)
}

/// A GET request carrying `$NVM_AUTH_HEADER` (sanitized like upstream's `nvm_sanitize_auth_header`),
/// which upstream sends with every download: indexes, checksums and tarballs.
fn request(url: &str) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
    let req = agent().get(url);
    match std::env::var("NVM_AUTH_HEADER") {
        Ok(h) if !h.is_empty() => {
            let clean: String = h
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || " :_.+/=~-".contains(*c))
                .collect();
            req.header("Authorization", clean)
        }
        _ => req,
    }
}

fn http_get(url: &str) -> Result<Vec<u8>, i32> {
    let mut r = request(url).call().map_err(|_| 4)?;
    let st = r.status().as_u16();
    if st == 404 {
        eprintln!("HTTP 404 at URL {url}");
        return Err(5);
    }
    if st >= 400 {
        eprintln!("download from {url} failed");
        return Err(4);
    }
    let mut b = Vec::new();
    r.body_mut()
        .as_reader()
        .read_to_end(&mut b)
        .map_err(|_| 4)?;
    Ok(b)
}

fn download(url: &str, dest: &Path, progress: bool) -> Result<String, i32> {
    // A download writes to a `.part` file and keeps it on Ctrl-C for `Range:` resume.
    install_ctrlc_handler();
    let mut retried_416 = false;
    let (mut have, mut resp) = loop {
        let have = fs::metadata(dest).map_or(0, |m| m.len());
        let mut req = request(url);
        if have > 0 {
            req = req.header("Range", format!("bytes={have}-"));
        }
        let resp = req.call().map_err(|_| {
            eprintln!("download from {url} failed");
            4
        })?;
        let st = resp.status().as_u16();
        if st == 416 && have > 0 && !retried_416 && fs::remove_file(dest).is_ok() {
            retried_416 = true;
            continue;
        }
        if st >= 400 {
            // curl --fail prints its own error line first
            eprintln!("curl: (22) The requested URL returned error: {st}");
            eprintln!("download from {url} failed");
            return Err(4);
        }
        break (have, resp);
    };
    let resumed = resp.status().as_u16() == 206;
    let mut f = if resumed {
        fs::OpenOptions::new()
            .append(true)
            .open(dest)
            .map_err(|_| 4)?
    } else {
        have = 0;
        File::create(dest).map_err(|_| 4)?
    };
    let total = resp.body().content_length().map(|l| l + have);
    let mut rd = resp.body_mut().as_reader();
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = have;
    let mut last = 0u64;
    loop {
        if INTERRUPTED.load(Ordering::Relaxed) {
            return Err(130);
        }
        let n = rd.read(&mut buf).map_err(|_| 4)?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n]).map_err(|_| 4)?;
        done += n as u64;
        if progress && done - last > 512 * 1024 {
            last = done;
            if let Some(t) = total {
                eprint!("\r{:5.1}%", done as f64 * 100.0 / t as f64);
            }
        }
    }
    if progress {
        eprintln!("\r100.0%");
    }
    drop(f);
    sha_file(dest).map_err(|_| 4)
}

fn sha_file(p: &Path) -> std::io::Result<String> {
    let mut f = File::open(p)?;
    let mut h = Sha256::new();
    let mut b = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            return Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect());
        }
        h.update(&b[..n]);
    }
}

fn extract(tarball: &Path, into: &Path) -> Result<(), i32> {
    let f = InterruptibleReader {
        inner: File::open(tarball).map_err(|_| 1)?,
    };
    let dec: Box<dyn Read> = if tarball.to_string_lossy().ends_with(".xz") {
        Box::new(liblzma::read::XzDecoder::new(f))
    } else {
        Box::new(flate2::read::GzDecoder::new(f))
    };
    let mut ar = tar::Archive::new(InterruptibleReader { inner: dec });
    ar.set_preserve_permissions(true);
    ar.set_unpack_xattrs(false);
    ar.set_preserve_ownerships(false);
    let map_err = |_| {
        if INTERRUPTED.load(Ordering::SeqCst) {
            130
        } else {
            1
        }
    };
    for e in ar.entries().map_err(map_err)? {
        if INTERRUPTED.load(Ordering::SeqCst) {
            return Err(130);
        }
        let mut e = e.map_err(map_err)?;
        let p = e.path().map_err(map_err)?.into_owned();
        let stripped: PathBuf = p.components().skip(1).collect();
        if stripped.as_os_str().is_empty() || stripped.components().any(|c| c.as_os_str() == "..") {
            continue;
        }
        let out = into.join(stripped);
        if let Some(d) = out.parent() {
            fs::create_dir_all(d).map_err(map_err)?;
        }
        e.unpack(&out).map_err(map_err)?;
    }
    Ok(())
}

/// `nvm_sanitize_path`: show `$NVM_DIR` and `$HOME` symbolically.
fn sanitize(nvm_dir: &str, p: &Path) -> String {
    let mut o = p.display().to_string();
    if o != nvm_dir {
        o = o.replace(nvm_dir, "${NVM_DIR}");
    }
    if let Ok(h) = std::env::var("HOME") {
        if !h.is_empty() && o != h {
            o = o.replace(&h, "${HOME}");
        }
    }
    o
}

/// Options for `nvmr-fetch install`.
struct Install<'a> {
    mirror: &'a str,
    version: &'a str,
    nvm_dir: &'a str,
    /// Version directory to move the extracted tree into; `None` leaves it in the cache (source builds).
    dest: Option<&'a Path>,
    source: bool,
    offline: bool,
    progress: bool,
}

impl<'a> Install<'a> {
    fn parse(mirror: &'a str, version: &'a str, nvm_dir: &'a str, flags: &'a [String]) -> Self {
        let has = |f: &str| flags.iter().any(|a| a == f);
        Install {
            mirror,
            version,
            nvm_dir,
            dest: flags
                .iter()
                .find_map(|a| a.strip_prefix("--dest="))
                .map(Path::new),
            source: has("--source"),
            offline: has("--offline"),
            progress: !has("--no-progress")
                && std::env::var("NVM_NO_PROGRESS").as_deref() != Ok("1"),
        }
    }
}

fn install(opts: &Install) -> i32 {
    let Install {
        mirror,
        version: ver,
        nvm_dir,
        source,
        offline,
        progress,
        ..
    } = *opts;
    let slug = if source {
        format!("node-{ver}")
    } else {
        slug(ver)
    };
    let file = format!("{slug}.tar.xz");
    let cdir = Path::new(nvm_dir)
        .join(if source { ".cache/src" } else { ".cache/bin" })
        .join(&slug);
    let tarball = cdir.join(&file);
    let part = cdir.join(format!("{file}.part"));
    let url = format!("{mirror}/{ver}/{file}");

    let want = if offline {
        None
    } else {
        let sums = match http_get(&format!("{mirror}/{ver}/SHASUMS256.txt")) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(c) => return c,
        };
        sums.lines().find_map(|l| {
            let mut it = l.split_whitespace();
            let (h, n) = (it.next()?, it.next()?);
            (n == file).then(|| h.to_string())
        })
    };

    let mut have_cache = false;
    if tarball.exists() {
        eprintln!("Local cache found: {}", sanitize(nvm_dir, &tarball));
        if offline {
            eprintln!(
                "Offline: using cached archive {}",
                sanitize(nvm_dir, &tarball)
            );
            have_cache = true;
        } else {
            eprintln!("Computing checksum with sha256sum");
            match (sha_file(&tarball).ok(), want.as_deref()) {
                (Some(got), Some(want)) if got == want => {
                    eprintln!(
                        "Checksums match! Using existing downloaded archive {}",
                        sanitize(nvm_dir, &tarball)
                    );
                    have_cache = true;
                }
                (Some(got), Some(want)) => {
                    eprintln!("Checksums do not match: '{got}' found, '{want}' expected.");
                    eprintln!("Checksum check failed!\nRemoving the broken local cache...");
                    let _ = fs::remove_file(&tarball);
                }
                _ => {
                    eprintln!("Checksum check failed!\nRemoving the broken local cache...");
                    let _ = fs::remove_file(&tarball);
                }
            }
        }
    } else if offline {
        eprintln!("Offline: no cached archive found for {slug}");
        return 4;
    }
    if !have_cache {
        if fs::create_dir_all(&cdir).is_err() {
            return 1;
        }
        eprintln!("Downloading {url}...");
        let got = match download(&url, &part, progress) {
            Ok(g) => g,
            Err(c) => return c,
        };
        eprintln!("Computing checksum with sha256sum");
        match want {
            Some(w) if w == got => {
                eprintln!("Checksums matched!");
                if fs::rename(&part, &tarball).is_err() {
                    return 1;
                }
            }
            Some(w) => {
                let _ = fs::remove_file(&part);
                eprintln!("Checksums do not match: '{got}' found, '{w}' expected.");
                return 6;
            }
            None => {
                let _ = fs::remove_file(&part);
                eprintln!("Checksums do not match: '{got}' found, '' expected.");
                return 6;
            }
        }
    }
    let files = cdir.join("files");
    // Ctrl-C: main thread aborts extract via `INTERRUPTED`, removes `files/`, keeps verified tarball.
    // Enable cooperative mode before creating `files/` and keep it through the rest of `install()`
    // so a second Ctrl-C during `remove_dir_all(&files)` or `rename` cannot abort cleanup mid-way.
    install_ctrlc_handler();
    IN_EXTRACT.store(true, Ordering::SeqCst);
    let _ = fs::remove_dir_all(&files);
    if fs::create_dir_all(&files).is_err() {
        return 1;
    }
    let ex = extract(&tarball, &files);
    if let Err(c) = ex {
        let _ = fs::remove_dir_all(&files);
        return if INTERRUPTED.load(Ordering::SeqCst) {
            130
        } else {
            c
        };
    }
    if INTERRUPTED.load(Ordering::SeqCst) {
        let _ = fs::remove_dir_all(&files);
        return 130;
    }
    let Some(vdir) = opts.dest else {
        return 0; // source build: the caller builds in `files/`
    };
    let parent = vdir.parent().unwrap_or_else(|| Path::new("."));
    let _ = fs::create_dir_all(parent);
    // Swap safely: move the previous install aside and restore it if the rename below fails,
    // instead of deleting it before the new files exist. `.old-*` names start with a dot, so
    // version enumeration (`starts_with('v')`) never picks them up.
    let old = parent.join(format!(".old-{slug}"));
    let _ = fs::remove_dir_all(&old);
    if vdir.exists() && fs::rename(vdir, &old).is_err() {
        return 1;
    }
    if fs::rename(&files, vdir).is_err() {
        let _ = fs::rename(&old, vdir);
        return 1;
    }
    let _ = fs::remove_dir_all(&old);
    0
}

fn main() {
    sigpipe::restore_default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rc = match args.as_slice() {
        [cmd, url] if cmd == "get" => match http_get(url) {
            Ok(b) => {
                let _ = std::io::stdout().write_all(&b);
                0
            }
            Err(c) => c,
        },
        [cmd, mirror, version, nvm_dir, flags @ ..] if cmd == "install" => {
            install(&Install::parse(mirror, version, nvm_dir, flags))
        }
        _ => {
            eprintln!("usage: nvmr-fetch get <url> | install <mirror> <version> <nvm_dir> [--dest=<dir>] [--source] [--offline] [--no-progress]");
            2
        }
    };
    exit(rc);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    #[test]
    fn download_resumes_with_range_header_and_416_retries_once() {
        let payload = b"hello world from nvmr-fetch resume test!".to_vec();
        let seen_ranges: Arc<Mutex<Vec<Option<String>>>> = Arc::new(Mutex::new(vec![]));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let payload_srv = payload.clone();
        let ranges_srv = seen_ranges.clone();

        let srv = thread::spawn(move || {
            for idx in 0..4 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                let mut range = None;
                loop {
                    line.clear();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some((k, v)) = line.split_once(':') {
                        if k.eq_ignore_ascii_case("range") {
                            range = Some(v.trim().to_string());
                        }
                    }
                }
                ranges_srv.lock().unwrap().push(range.clone());
                match idx {
                    0 => {
                        // 206 resume from byte 5
                        let rest = &payload_srv[5..];
                        let hdr = format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            rest.len()
                        );
                        stream.write_all(hdr.as_bytes()).unwrap();
                        stream.write_all(rest).unwrap();
                    }
                    1 => {
                        // 416 when have > 0 -> should retry once without Range
                        stream
                            .write_all(b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .unwrap();
                    }
                    2 => {
                        // retry after 416 -> 200 full body
                        let hdr = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            payload_srv.len()
                        );
                        stream.write_all(hdr.as_bytes()).unwrap();
                        stream.write_all(&payload_srv).unwrap();
                    }
                    _ => {
                        // 416 on non-Range request -> must NOT recurse
                        stream
                            .write_all(b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .unwrap();
                    }
                }
            }
        });

        let dir = std::env::temp_dir().join(format!("nvmr-fetch-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let url = format!("http://127.0.0.1:{port}/node.tar.xz");

        // 1) Resume from 5-byte .part file
        let p1 = dir.join("a.part");
        fs::write(&p1, &payload[..5]).unwrap();
        let sha1 = download(&url, &p1, false).unwrap();
        assert_eq!(fs::read(&p1).unwrap(), payload);

        // 2) 416 on oversized .part retries once without Range and succeeds
        let p2 = dir.join("b.part");
        fs::write(&p2, vec![b'x'; 100]).unwrap();
        let sha2 = download(&url, &p2, false).unwrap();
        assert_eq!(sha1, sha2);
        assert_eq!(fs::read(&p2).unwrap(), payload);

        // 3) 416 with no existing file fails immediately without recursing
        let p3 = dir.join("c.part");
        assert_eq!(download(&url, &p3, false), Err(4));

        srv.join().unwrap();
        let ranges = seen_ranges.lock().unwrap();
        assert_eq!(
            ranges.as_slice(),
            &[
                Some("bytes=5-".to_string()),
                Some("bytes=100-".to_string()),
                None,
                None,
            ]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn interruptible_reader_aborts_when_flag_set() {
        INTERRUPTED.store(true, Ordering::SeqCst);
        let mut r = InterruptibleReader {
            inner: &b"abcdef"[..],
        };
        let mut buf = [0u8; 4];
        let err = r.read(&mut buf).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::Other);
        INTERRUPTED.store(false, Ordering::SeqCst);
    }
}
