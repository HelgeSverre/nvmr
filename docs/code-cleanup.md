# Code Cleanup Evidence — `nvmr`

## 1. Scope & Baseline

- **Repository**: `/Users/helge/code/nvm-fast` (`nvmr` v0.1.3, monolithic single crate with two binaries: `nvmr` and `nvmr-fetch`)
- **Baseline revision**: `e2dd666eb29abf979dc1bc09f9e9ded04f08c261` (clean worktree at start)
- **Reference contract**: `nvm-compat-spec.md` (§12 deliberate upstream quirks, §15 deliberate differences), upstream nvm `v0.40.8` (`/opt/nvm-upstream` inside `nvmr-dev`)
- **Included paths**: `src/` (`main.rs`, `install.rs`, `store.rs`, `remote.rs`, `npm.rs`, `eval.rs`, `pathedit.rs`, `colors.rs`, `sigpipe.rs`, `bin/nvmr-fetch.rs`), `nvm.sh`, `nvm.fish`, `nvm-exec`, `install.sh`, `bash_completion`, `build.rs`, `scripts/`, `tests/`
- **Excluded paths**: `bench/`, `dist/`, `docker/`, `docs/performance/`, `.github/`, `nvm-compat-spec.md`, `src/help.txt`
- **External tracker / publishing**: Local issue records only (no external tracker writes, pushes, or PRs authorized).

## 2. Validation Matrix

| Gate ID | Requirement source | Snapshot | Toolchain / runtime | Platform / target | Build mode | Build command | Tested artifact | Test command / cwd | Outcome |
|---|---|---|---|---|---|---|---|---|---|
| `G1-base` | `AGENTS.md` (`scripts/verify.sh`) | `e2dd666` (clean) | `rustc 1.99.1` (`nvmr-dev` Docker) | `linux/aarch64` | `release` | `cargo build --release` (fresh target vol) | `/src/target/release/{nvmr,nvmr-fetch}` | `scripts/verify.sh` (`/Users/helge/code/nvm-fast`) | **PASS** (`ALL GREEN`: rustfmt, clippy, 15 unit tests, 23 upstream parity scenarios, colour, bash+zsh, POSIX lazy IFS, auto-cd, fish, read-only, Ctrl-C, completion, sigpipe, portability) |
| `G2-base` | `code-cleanup` debug-mode coverage | `e2dd666` (clean) | `rustc 1.99.1` (`nvmr-dev` Docker) | `linux/aarch64` | `debug` | `cargo test` | `target/debug/deps/nvmr-*` | `scripts/d.sh sh -c 'cargo clippy --all-targets -- -D warnings && cargo test'` | **PASS** (clippy clean, 15/15 unit tests passed) |
| `G-gap-1` | `.github/workflows/release-bundles.yml` | — | GitHub Actions `ubuntu-24.04` x86_64/arm64, `macos-15` arm64/x86_64 | Linux x86_64, macOS arm64/x86_64 | `release` (musl static / darwin) | `scripts/bundle.sh` / `cargo build --release --locked` | — | Not executed locally (no host execution per `AGENTS.md`; no CI PR) | **GAP** |
| `G1-A1` | Sweep A debug + release unit & clippy | `e2dd666+SweepA` | `rustc 1.99.1` (`nvmr-dev`) | `linux/aarch64` | `debug` + `release` | `cargo build --release` / `cargo test` | `target/release/{nvmr,nvmr-fetch}`, `target/debug/deps/nvmr*` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (debug+release), `cargo test` (debug+release: 18 `nvmr` + 2 `nvmr-fetch`) | **PASS** (20/20 tests) |
| `G2-A1` | Sweep A shell + Ctrl-C + parity checks | `e2dd666+SweepA` | `rustc 1.99.1` (`nvmr-dev`) | `linux/aarch64` | `release` | `cargo build --release` | `target/release/{nvmr,nvmr-fetch}` | `scripts/d.sh bash /src/scripts/all.sh` (post-Challenge Verify snapshot) | **PASS** (`ALL GREEN`: rustfmt, clippy, 20 unit tests, 23 upstream parity scenarios, colour, bash+zsh, POSIX lazy IFS, auto-cd, fish `cd_hook=gone`, read-only `ro-uninstall rc=1` + `fish-ro`, Ctrl-C `.part` resume + clean extract, completion, sigpipe, portability) |
| `G1-B1` | Sweep B debug clippy + unit tests | `e2dd666+SweepA+B` | `rustc 1.99.1` (`nvmr-dev`) | `linux/aarch64` | `debug` | `cargo test` | `target/debug/deps/nvmr*` | `scripts/d.sh bash -c 'cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test'` | **PASS** (clippy clean, 20/20 unit tests) |
| `G2-final` | `AGENTS.md` clean-room release gate | `e2dd666+SweepA+B` | `rustc 1.99.1` (`nvmr-dev`, fresh target vol) | `linux/aarch64` | `release` | `cargo build --release` | `/src/target/release/{nvmr,nvmr-fetch}` | `scripts/verify.sh` (`/Users/helge/code/nvm-fast`) | **PASS** (`ALL GREEN`: rustfmt, clippy, 20/20 unit tests, fresh XDG fish install, all 23 upstream parity scenarios via `tests/compare.sh`, colour, bash+zsh, POSIX lazy IFS, native cd hook, fish `cd_hook=gone`, read-only `ro-uninstall rc=1` + `fish-ro`, Ctrl-C `.part` resume + clean extract, completion, sigpipe, portability) |

---

## 3. Sweep A — State-Machine Inventory

| ID | Machine | Owner / Resource | Representation & Identity | Entry Points | Linked Machines | Disposition |
|---|---|---|---|---|---|---|
| `M1` | Per-version Install Lock | `InstallLock` (`src/install.rs`) / `$NVM_DIR/.cache/locks/<sanitized_ver>` | `Option<PathBuf>`; atomic `mkdir`; `Drop` removes dir | `cmd_install` | `M2`, `M3`, `M4` | Inspected → Changing (`A-03`) |
| `M2` | Binary/Source Fetch & Staging | `nvmr-fetch` (`src/bin/nvmr-fetch.rs`) / `.cache/{bin,src}/<slug>/`, `<version_dir>` | Filesystem staging (`<slug>.tar.xz`, `.part`, `files/`, `.old-<slug>`), `INTERRUPT_CLEANUP` | `nvmr-fetch install` via `install::fetch` | `M1`, `M3`, `M5` | Inspected → Changing (`A-01`, `A-02`) |
| `M3` | Install Signal / Interrupt Lifecycle | `INTERRUPTED: AtomicBool` (`src/install.rs`), `ctrlc` handler in `nvmr` & `nvmr-fetch` | Process-wide `AtomicBool`; `ctrlc::set_handler` | `cmd_install`, `nvmr-fetch install` | `M1`, `M2`, `M4` | Inspected → Changing (`A-02`, `A-03`) |
| `M4` | Source Build Lifecycle | `build_from_source` (`src/install.rs`) / `.cache/src/node-<ver>/files`, `<version_dir>` | Sequential `fetch(--source) -> configure -> make -> make install` | `cmd_install` (`-s` or fallback) | `M1`, `M2`, `M3` | Inspected (verified under `A-03` lock/SIGINT) |
| `M5` | Store & Version/Alias Resolution | `Store` (`src/store.rs`) / `$NVM_DIR/versions/`, `$NVM_DIR/alias/`, `$NVM_DIR/.cache/bin/` | `Store::{listing_cache_enabled, listing_cache}`, alias files, `"system"` sentinel | `version`, `resolve_alias`, `cached`, `is_installed`, `cmd_uninstall`, `run_with` | `M2`, `M6`, `M7` | Inspected → Changing (`A-01`, `A-04`, `A-06`, `A-07`) |
| `M6` | Shell Eval Channel & Env Lifecycle | `nvm.sh`, `nvm.fish`, `src/eval.rs`, `src/main.rs` (`use`/`deactivate`/`unload`) | `Eval.vars` (`HashMap<String, Option<String>>`), `$NVM_EVAL_FILE` (`eval.$$`/`eval.$fish_pid`/`mktemp`), `NVM_BIN`/`NVM_INC`/`PATH` | Every `nvm` call, `nvm unload` | `M5`, `M7` | Inspected → Changing (`A-05`) |
| `M7` | Lazy Activation & Auto-CD Hooks | `nvm.sh` (`__NVM_LAZY_PENDING`, `nvm_auto_cd`), `nvm.fish` (`__nvm_cd`) | Shell variables, stub functions, `chpwd`/`PWD` hooks | `source nvm.sh [--lazy]`, `cd` | `M5`, `M6` | Inspected → Changing (`A-05`) |
| `M8` | Bundle Installer | `install.sh` / `mktemp -d`, `$NVM_DIR/<file>.new`, profile, fish `conf.d` | Staging dir + per-file copy/rename + trap | `sh install.sh` | `M6` | Inspected → Changing (`A-07`) |

### Key Transition Tables (Machines Changing in Sweep A)

#### `M1` — Per-version Install Lock (`src/install.rs`)
| From | Event / Entry Point | Guard | Owner / Linearization / I/O | To | Failure / Retry / Duplicate / Cancel | Evidence |
|---|---|---|---|---|---|---|
| `Unlocked` | `InstallLock::acquire(ver)` | `create_dir_all(.cache/locks)` succeeds | Atomic `mkdir(.cache/locks/<ver>)` | `Locked(Some(path))` | `create_dir_all` fails → `NoLockFallback(None)` | `A-03` |
| `Unlocked` | `InstallLock::acquire(ver)` | `AlreadyExists` + `stale > 0` + `mtime > stale*60s` | Atomic `rename(&lock, &stale_tmp)` → only winner removes `&stale_tmp` and retries `mkdir` | `Polling` → `Locked` | Loser gets `NotFound` on rename and retries without deleting winner's lock | `A-03` |
| `Polling` | `create_dir(&lock)` returns `NotFound` | `.cache/locks` deleted (e.g. `nvm cache clear`) | `create_dir_all(&root)` and retry; if that fails → `NoLockFallback(None)` | `Polling` \| `NoLockFallback` | Avoids 600s spin on `ENOENT` | `A-03` |
| `Polling` | `create_dir(&lock)` returns `PermissionDenied` | Read-only `.cache/locks` | Immediate fallback | `NoLockFallback(None)` | Avoids 600s spin on `EACCES` | `A-03` |
| `Locked` | `valid(cx)` re-check after acquire | Another install finished while waiting | Skip fetch/build; set `was_installed = true` | `AlreadyInstalled` | Prevents overwriting active `vdir` during peer's post-install `npm` | `A-03` |
| `Locked` | `cmd_install` returns (normal, error, or SIGINT rc 130) | `Drop` on `InstallLock` | `remove_dir` / `remove_dir_all` | `Unlocked` | Held across `valid(cx)` and post-install `npm` mutations; released on exit | `A-03` |

#### `M2` — Binary/Source Fetch & Staging (`src/bin/nvmr-fetch.rs`)
| From | Event / Entry Point | Guard | Owner / Linearization / I/O | To | Failure / Retry / Duplicate / Cancel | Evidence |
|---|---|---|---|---|---|---|
| `Init` | `install(opts)` | `!offline` | Fetch `SHASUMS256.txt` before creating `$cdir` | `HaveShasum` | Failure returns 4/5 without creating empty `$cdir` (no `cached()` poisoning) | `A-01` |
| `HaveShasum` | `tarball.exists()` | SHA256 matches `want` | Reuse verified `<slug>.tar.xz` | `ReadyToExtract` | Mismatch removes broken `<slug>.tar.xz` and proceeds to `Download` | `A-01` |
| `HaveShasum` | `!have_cache` | `download(&url, &part, progress)` | `create_dir_all(&cdir)`, `Range: bytes={have}-` on `<slug>.tar.xz.part` | `DownloadedPart` | HTTP 416 retries **at most once** if `have > 0` & `remove_file(&part)` succeeds; SIGINT exits 130 keeping `.part` | `A-01` |
| `DownloadedPart` | SHA256 check | `got == want` | Atomic `rename(&part, &tarball)` | `ReadyToExtract` | Mismatch removes `&part` and returns 6 (never trusted by `--offline`) | `A-01` |
| `ReadyToExtract` | `extract(&tarball, &files)` | `INTERRUPTED` checked in reader & entry loop | Main thread unpacks; on `SIGINT`, main thread aborts unpack, removes `files/`, exits 130 | `Extracted` \| `Aborted(130)` | Eliminates concurrent `ctrlc`-thread vs main-thread `remove_dir_all` race | `A-02` |
| `Extracted` | Swap into `vdir` (`--dest`) | `dest.is_some()` | `rename(vdir, .old)` → `rename(files, vdir)` → `remove_dir_all(.old)` | `Installed` | On `rename(files, vdir)` failure restores `.old` → `vdir` | `M2` |

---

## 4. Sweep A — Issue Records

| ID | Priority | Shared Root Cause / Invariant | Reachable Trace | Fix / Batch | Evidence IDs | Current Status |
|---|---|---|---|---|---|---|
| `A-01` | **High** | `nvmr-fetch` writes partial downloads to final `<slug>.tar.xz` and creates `$cdir` before network success, breaking `Range:` resume, `--offline`, `Store::cached()`, and HTTP 416 retry bound | (1) `nvm install` + Ctrl-C + retry deletes partial tarball before `download()` (`have=0`, no `Range:`). (2) `--offline` accepts truncated/corrupt tarball. (3) HTTP 416 recurses infinitely. (4) Failed install leaves empty `.cache/bin/<slug>/` poisoning `Store::cached()`. | **Batch A1**: download to `<slug>.tar.xz.part`, create `$cdir` after `SHASUMS256.txt`, verify then atomically rename `.part` → `.tar.xz`, delete `.part` on sha mismatch, cap HTTP 416 retry to 1 when `have > 0`, require `<slug>.tar.xz` file in `Store::cached()`. | `G1-A1`, `G2-A1` | **Verified** (Sweep A Verify clean + `all.sh` `ALL GREEN`) |
| `A-02` | **High** | `nvmr-fetch` `ctrlc` signal thread calls `remove_dir_all(&files)` + `exit(130)` while main thread is unpacking into `files/` | Ctrl-C during `extract()` races `remove_dir_all` against `create_dir_all`/`unpack` → `ENOTEMPTY` ignored → partial `files/` leaked. | **Batch A1 + Challenge repair**: cooperative `AtomicBool` interrupt flag checked via `InterruptibleReader` (`ErrorKind::Other`, avoiding `EINTR` retry loops) and entry loop; `IN_EXTRACT` enabled before `create_dir_all(&files)` and held through cleanup/rename. | `G1-A1`, `G2-A1` | **Verified** (Sweep A Verify clean + `all.sh` `ALL GREEN`) |
| `A-03` | **High** | `InstallLock` TOCTOU stale steal, non-`EEXIST` 600s spin, missing post-lock `is_installed` re-check, premature lock drop before post-install `npm`, and swallowed `SIGINT` during post-install `npm` | (1) Two `nvm install` with stale lock both delete lock → concurrent corruption. (2) `nvm cache clear` or `0555` `.cache/locks` → 600s hang. (3) Concurrent `nvm install` overwrites `vdir` during peer's `npm` steps. (4) Ctrl-C during `--latest-npm`/`default-packages`/`reinstall` ignored, exits 0. | **Batch A2 + Challenge repair**: `.steal-<name>` serialized stale-lock steal (no ABA or busy-spin), handle `NotFound`/`PermissionDenied`, install `ctrlc` handler before `InstallLock::acquire`, check `is_interrupted()` at top of loop and across `npm` steps, re-check `valid(cx)` after acquire, hold `_lock` through post-install `npm` steps. | `G1-A1`, `G2-A1` | **Verified** (Sweep A Verify clean + `all.sh` `ALL GREEN`) |
| `A-04` | **High** | `Store::version` / `version_via_alias` / `resolve_alias` / `stable_or_unstable` has no shared cycle-detection set across recursive calls | `nvm alias v20 20 && nvm version v20` or `nvm alias stable node && nvm version stable` → stack overflow crash. | **Batch A3**: thread `seen: &mut Vec<String>` through `version_inner` / `version_via_alias` / `stable_or_unstable` returning `Err("∞")` on any cycle. | `G1-A1`, `G2-A1` | **Verified** (Sweep A Verify clean + `all.sh` `ALL GREEN`) |
| `A-05` | **High** | Shell integration state bugs across `zsh`, `fish`, `noclobber`, and subshells (`nvm.sh`, `nvm.fish`, `src/main.rs` `unload`) | (1) `NVM_LAZY=1` in `zsh` fails to word-split `${NVM_LAZY_CMDS:-...}`. (2) `nvm_auto_cd` in `zsh` aborts with `no matches found` on `versions/io.js/v22.*`. (3) `set -C` breaks `: >"$__nvm_ef"` and leaves stale eval for `nvm exec`. (4) Concurrent subshells collide on `eval.$$`. (5) `nvm.fish` silent no-op on read-only `$NVM_DIR`. (6) `nvm unload` in fish leaves `__nvm_cd` and helpers active. | **Batch A4 + Challenge repair**: POSIX parameter-expansion splitting in lazy stubs/load, `setopt local_options null_glob` in `nvm_auto_cd` on zsh, `: >\|"$__nvm_ef"`, `mktemp` in subshells (`BASHPID` / `ZSH_SUBSHELL = 0`), `mktemp` fallback in `nvm.fish`, erase all fish functions in `unload`, asserted in `all.sh`. | `G1-A1`, `G2-A1` | **Verified** (Sweep A Verify clean + `all.sh` `ALL GREEN`) |
| `A-06` | **Medium-High** | `"system"` sentinel passed to `version_dir("system")`, `cmd_uninstall` ignores `remove_dir_all` error, and `--offline --lts=<name>` ignores `flags_lts` | (1) `exec`/`run`/`reinstall-packages`/`uninstall` with `system` use nonexistent `$NVM_DIR/versions/node/system`. (2) `cmd_uninstall` on read-only dir prints success, deletes aliases, exits 0. (3) `nvm install --offline --lts=hydrogen` / `--lts=-1` resolves `lts/*` or literal `lts/-1`. | **Batch A3 + Challenge repair**: handle `"system"` properly in `run_with`, `reinstall-packages`, `cmd_install`, `cmd_uninstall`; check `remove_dir_all` error in `cmd_uninstall` (rc 1, asserted in `all.sh`); use `lts_for_resolve` + alias-resolved cache lookup in `--offline`. | `G1-A1`, `G2-A1` | **Verified** (Sweep A Verify clean + `all.sh` `ALL GREEN`) |
| `A-07` | **Low-Medium** | Non-atomic writes to shared aliases (`alias/*`, `alias/lts/*`), `$NVM_DIR/current` symlink, and `install.sh` temp files/traps | Concurrent `ls-remote`/`alias`/`use` observes truncated alias or missing/stale `current` symlink; concurrent `install.sh` collides on `.new` or leaks `mktemp -d` on `INT`/`TERM`. | **Batch A4 + Challenge repair**: atomic alias/symlink helpers in `Store`, `.tmp-*` filtering in `alias_names`/`lts_minus`/`lts_name`, PID-scoped `.new.$$`, `chmod +x` before `mv`, explicit `EXIT`/`INT`/`TERM` traps in `install.sh`. | `G1-A1`, `G2-A1` | **Verified** (Sweep A Verify clean + `all.sh` `ALL GREEN`) |

### Hypotheses / Deferred / Out-of-Scope Notes (Not Confirmed Bugs)
- `build_from_source` partial `make install` cleanup (`src/install.rs:689-695`): source builds are rare and prefix-installed directly by upstream `make install`; deferred unless a concrete regression arises.
- `Store::cached()` scanning `.cache/src/` for `--offline -s`: spec §4.6 notes it, but `nvmr-fetch --offline --source` needs matching source-tarball conventions; noted as coverage gap.
- `nvm.sh` under `set -e` on read-only `$NVM_DIR`: upstream `nvm.sh` has known `set -e` caveats; `portability.sh` tests `set -eu` on writable `$NVM_DIR`.
- `install.sh` with `PROFILE=/dev/null` and fish `conf.d`: intentional per `scripts/install-test.sh` (fresh XDG fish install test).
- `SIGPIPE` during source-build `nvm install` leaking `InstallLock`: low likelihood; mitigated by `NVM_INSTALL_LOCK_STALE` (now TOCTOU-free after `A-03`).

---

## 5. Round Log

### Sweep A — Discover (baseline `e2dd666`)
- **Assignments**:
  - Reviewer 1 (Lifecycle): `src/install.rs`, `src/bin/nvmr-fetch.rs`, `src/store.rs`, `src/npm.rs`, `install.sh`.
  - Reviewer 2 (Retries & Concurrency): `src/install.rs`, `src/bin/nvmr-fetch.rs`, `src/remote.rs`, `src/store.rs`, `src/sigpipe.rs`, `nvm.sh`, `nvm.fish`.
  - Reviewer 3 (Consumers & Coverage): `nvm.sh`, `nvm.fish`, `nvm-exec`, `bash_completion`, `src/main.rs`, `src/eval.rs`, `src/pathedit.rs`, `src/colors.rs`, `src/npm.rs`.
- **Synthesis**: 7 grouped confirmed issue records (`A-01`–`A-07`); coordinator independently verified `scripts/sigint-test.sh` (`tail -3` masked `A-01`) and `scripts/portability.sh` (arg-ignoring `node` stub masked `A-05` zsh lazy bug), and checked upstream `/opt/nvm-upstream/nvm.sh` for `system` sentinel semantics (`A-06`).
- **Baseline gates**: `G1-base` (`scripts/verify.sh` release) PASS; `G2-base` (`cargo clippy` + `cargo test` debug) PASS.

### Sweep A — Challenge & Verify
- **Challenge (rotated)**: Caught 7 concrete defects (`.steal-<name>` ABA guard, `ctrlc` handler placement before `InstallLock::acquire`, `IN_EXTRACT` boundary window, `lts_for_resolve` in `--offline`, `.tmp-*` filtering in alias/LTS enumerators, `install.sh` exiting signal traps, `scripts/all.sh` assertions). All 7 repaired.
- **Verify (rotated)**: All 3 reviewers reported clean on the Challenge repair delta (1 minor `is_interrupted()` top-of-loop note folded into Sweep B). `scripts/d.sh bash /src/scripts/all.sh` (`G2-A1`) finished `ALL GREEN`.

---

## 6. Sweep B — Module Depth Inventory & Dispositions

| Module / Cluster + Callers | Caller Knowledge Before | Owner Decision & Deletion Test | New Interface / Callers After | Removed Surface / Provenance / Compatibility | Evidence IDs | Disposition |
|---|---|---|---|---|---|---|
| `src/store.rs` (`main.rs`, `install.rs`, `remote.rs`, `npm.rs`) | Callers repeated `ls_current(&env::var("PATH")...)` 11×, duplicated `system_node` in `main.rs` (spawning `node --version` 2× in `cmd_use`), duplicated `"system"` vs `version_dir/bin` dispatch, owned `walk_aliases` in `main.rs`, exposed `write_atomic` publicly | **Retain & deepen**: `Store` is the single owner of `$NVM_DIR` state, aliases, `current`, and `system` node discovery | `Store::current()`, `Store::system_bin()`, `Store::bin_dir(v)`, `Store::alias_names()`; `system_node()` aligned with `pathedit::strip_path`; `write_atomic` private | Deleted `main::system_node`, `main::walk_aliases`; privatized `Store::write_atomic` (all `baseline` internal; zero CLI/external impact) | `G1-B1`, `G2-final` | **Verified** |
| `src/remote.rs` (`main.rs`, `install.rs`) | `remote::lts_name` duplicated `Store::lts_minus` directory scan + filter + sort (`std::fs` import only used there) | **Retain & deepen**: delegate `-N` lookup to `Store::lts_minus` | `remote::lts_name` calls `st.lts_minus(n)`; `std::fs` removed from `remote.rs` | Duplicate `alias/lts` scan removed (`baseline` internal) | `G1-B1`, `G2-final` | **Verified** |
| `src/colors.rs` (`main.rs`, `remote.rs`) | `main.rs` built a 6-slot dummy `colors::Pal(["0;90", ...])` 3× just to print `"->"` | **Retain & deepen**: keep all ANSI escape codes inside `colors.rs` | `colors::arrow(&cx.pal) -> &'static str` | Removed 3 throwaway `Pal` allocations in `main.rs` (`baseline` internal) | `G1-B1`, `G2-final` | **Verified** |
| `src/eval.rs` (`main.rs`, `install.rs`) | `main.rs` accessed `cx.ev.buf` directly and called free `flush_eval(&cx.ev.buf)`; `q` was `pub` with zero external callers | **Retain & deepen**: encapsulate `Eval.buf` | `Eval::flush(&self)`, `Eval::push_raw(&mut self, &str)`, private `buf` & `q` | Removed `pub fn flush_eval`, `pub fn q`, `pub buf` (`baseline` internal) | `G1-B1`, `G2-final` | **Verified** |
| `src/main.rs` & `src/install.rs` (CLI & install) | Dead mutual-exclusion check in `cmd_install`, redundant `arg` rebinding in `cmd_uninstall`, tautological guard in `cmd_use` | **Retain & clean**: consume deepened `Store`/`colors`/`Eval` APIs and delete dead branches | Narrower callers, net -110 lines across `main.rs`/`install.rs` | Dead internal branches removed (`baseline` internal) | `G1-B1`, `G2-final` | **Verified** |
| `src/pathedit.rs`, `src/sigpipe.rs`, `src/npm.rs`, `src/bin/nvmr-fetch.rs`, `build.rs` | Already narrow, cohesive, or load-bearing for libc-only startup latency | **Retain unchanged** (deletion test: moving would leak logic or break binary split) | Unchanged | None | `G1-B1`, `G2-final` | **Retained unchanged** |
| `nvm.sh`, `nvm.fish`, `nvm-exec`, `install.sh`, `bash_completion` | Thin shell/packaging boundary (hardened in Sweep A) | **Retain unchanged** (already hardened in Sweep A) | Unchanged in Sweep B | None | `G2-final` | **Retained** |
| `scripts/` (50 files) → `scripts/` (3 files) + `tests/` (46 files) | 50 files dumped flat: 3 dev/build tools, 1 unused scratch script (`journey.sh`), 2 runners, 12 integration tests, 32 parity scenarios | **Clean & separate**: keep `scripts/` lean for `d.sh`, `bundle.sh`, `verify.sh` (preserving CI, `bench/docker.sh`, `README.md`); move tests into `tests/{all.sh,compare.sh,integration/,scenarios/}`; delete `journey.sh` | `scripts/{d.sh,bundle.sh,verify.sh}`, `tests/{all.sh,compare.sh,integration/*,scenarios/*}`, updated `AGENTS.md` | Deleted `scripts/journey.sh` (unused scratch); moved 46 test files (`baseline` internal harness; CI/bench entrypoints preserved) | `G2-final` | **Verified** |

---

## 7. Final Verification & Remaining Limitations

- **Validation stage**: **Locally verified** (`G1-B1` debug clippy + 20/20 unit tests PASS; `G2-final` clean-room `scripts/verify.sh` release gate `ALL GREEN`).
- **Sweep B Challenge**: All 3 rotated reviewers reported **zero behavioral or structural defects** on the exact final snapshot tested by `G2-final`.
- **Remaining limitations / gaps**:
  - Release bundle CI matrix (`G-gap-1`: Linux x86_64/arm64 musl static bundles and macOS arm64/x86_64 native bundles in `.github/workflows/release-bundles.yml`) was not executed locally (no host execution per `AGENTS.md`; no CI PR created).
  - Minor non-blocking visibility polish noted in Sweep B Challenge (`Store::system_bin` and `Store::ls_current` could be privatized if `cmd_auto` switches to `cx.st.current()`); left untouched to preserve the clean-room `G2-final` verified snapshot.
  - Bounded deterministic tests do not prove exhaustive concurrency safety under arbitrary OS scheduling or `SIGKILL` during the µs `.steal-<name>` critical section.
