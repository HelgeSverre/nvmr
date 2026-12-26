#!/bin/bash
# Runs inside the dev container: build, unit tests, every parity harness. Exit non-zero on any failure.
cd /src || exit 1
fail=0
step() { printf '\n##### %s\n' "$1"; }
chk() { if "$@"; then echo "PASS"; else echo "FAIL: $*"; fail=1; fi; }
step "rustfmt";     cargo fmt --check >/dev/null 2>&1 && echo PASS || { echo "FAIL: cargo fmt --check"; fail=1; }
step "clippy";      cargo clippy --release --all-targets -- -D warnings 2>&1 | tail -3; [ "${PIPESTATUS[0]}" = 0 ] || fail=1
step "cargo test";  cargo test --release 2>&1 | grep "test result"; [ "${PIPESTATUS[0]}" = 0 ] || fail=1
step "cargo build"; cargo build --release 2>&1 | tail -1; [ "${PIPESTATUS[0]}" = 0 ] || fail=1
step "fresh XDG fish install"; chk bash /src/tests/integration/install-test.sh
for s in scenario scenario2 scenario3 scenario4 scenario5 scenario6 scenario7 scenario8 scenario9 scenario10 scenario11 scenario11b scenario12 scenario13 scenario14 scenario15 scenario16 scenario17 scenario18 scenario19 scenario20 scenario21 scenario22; do
  step "$s vs upstream"; out="$(SC=$s.sh DIFFMAX=60 /src/tests/compare.sh 2>&1)"; echo "$out" | head -70; echo "$out" | grep -q '^IDENTICAL' || fail=1
done
step "colour (pty)";  out="$(/src/tests/integration/colour-cmp.sh 2>&1)"; echo "$out" | tail -20; echo "$out" | grep -q 'COLOUR-IDENTICAL' || fail=1
step "colour ls-remote (pty)"; out="$(DIFFMAX=40 /src/tests/integration/colour-cmp-remote.sh 2>&1)"; echo "$out" | tail -8; echo "$out" | grep -q 'REMOTE-COLOUR-DONE' && ! echo "$out" | grep -q '^[-+][^-+]' || fail=1
step "bash+zsh";      out="$(/src/tests/integration/shell-test.sh 2>&1)"; echo "$out" | grep -E '^(#####|IDENTICAL|[<>])'; [ "$(echo "$out" | grep -c '^IDENTICAL')" = 3 ] || fail=1
step "POSIX lazy IFS"; chk bash /src/tests/integration/posix-extra-test.sh
step "native cd hook"; chk bash /src/tests/integration/auto-cd-test.sh
step "fish";          out="$(/src/tests/integration/fish-test.sh 2>&1)"; echo "$out"; echo "$out" | grep -q 'unload: gone cd_hook=gone' && echo "$out" | grep -q 'cd a: v=v20.20.2' || fail=1
step "read-only NVM_DIR"; out="$(/src/tests/integration/readonly-test.sh 2>&1)"; echo "$out"; echo "$out" | grep -q 'after use: /tmp/ro/versions/node/v20.11.0/bin/node bin=/tmp/ro/versions' && echo "$out" | grep -q 'ro-uninstall rc=1' && echo "$out" | grep -q 'fish-ro: /tmp/ro/versions/node/v20.11.0/bin/node bin=/tmp/ro/versions' || fail=1
step "Ctrl-C";        out="$(/src/tests/integration/sigint-test.sh 2>&1)"; echo "$out"; for w in 'download interrupted rc=130' 'resume rc=0' 'first-download extract interrupted rc=130' 'first-download files dir present after interrupt: no' 'extract interrupted rc=130' 'files dir present after interrupt: no; version dir: no' 'nvm install rc=130' 'lock left behind: $'; do echo "$out" | grep -q "$w" || { echo "FAIL: missing '$w'"; fail=1; }; done
step "completion";    out="$(/src/tests/integration/completion-test.sh 2>&1)"; echo "$out"; echo "$out" | grep -q 'COMPLETION-OK' || fail=1
step "closed pipe";   out="$(/src/tests/integration/sigpipe-test.sh 2>&1)"; echo "$out"; echo "$out" | grep -q 'closed pipe: quiet' || fail=1
step "portability";   /src/tests/integration/portability.sh 2>&1 | tee /tmp/port.txt; grep -qE 'error|not found' /tmp/port.txt && fail=1
echo; [ $fail = 0 ] && echo "ALL GREEN" || echo "FAILURES PRESENT"
exit $fail
