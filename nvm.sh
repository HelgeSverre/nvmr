# nvm (native): thin shell integration around nvmr. Source from your shell profile exactly like upstream nvm.sh.
# Supports: --no-use, --install, NVM_LAZY=1 (stub node/npm/npx/... until first use), NVM_LAZY_PATH=1.
# Works in bash, zsh and any POSIX sh that provides `local`-free function bodies (names are prefixed instead).
if [ -z "${NVM_DIR-}" ]; then
  if [ -n "${BASH_SOURCE-}" ]; then __nvm_src="${BASH_SOURCE}"
  elif [ -n "${ZSH_VERSION-}" ]; then __nvm_src="${(%):-%x}"
  else __nvm_src="$0"; fi
  NVM_DIR="$(cd "$(dirname "${__nvm_src}")" >/dev/null 2>&1 && pwd)"
  export NVM_DIR
  unset __nvm_src
else
  case $NVM_DIR in
    *[!/]*/)
      NVM_DIR="${NVM_DIR%"${NVM_DIR##*[!/]}"}"
      export NVM_DIR
      printf '%s\n' 'Warning: $NVM_DIR should not have trailing slashes' >&2
      ;;
  esac
fi
if [ -z "${NVM_CD_FLAGS-}" ]; then export NVM_CD_FLAGS=''; fi
if [ -n "${ZSH_VERSION-}" ]; then NVM_CD_FLAGS="-q"; fi

# --- the nvm function: run nvmr, then source whatever shell statements it queued (spec §1.1) ---
# Fast path needs a writable cache dir for the per-shell eval file; read-only installs fall back to mktemp.
__nvm_fast=
if [ -d "$NVM_DIR/.cache" ]; then
  [ -w "$NVM_DIR/.cache" ] && __nvm_fast=1
elif [ -w "$NVM_DIR" ]; then
  __nvm_fast=1
fi

nvm() {
  if [ "$#" -lt 1 ]; then set -- --help; fi
  if [ -n "${__NVM_LAZY_PENDING-}" ]; then __nvm_lazy_load; fi
  __nvm_tmp=
  if [ -n "$__nvm_fast" ] && [ "${ZSH_SUBSHELL:-0}" = 0 ] && [ "${BASHPID:-$$}" = "$$" ]; then
    # One spawn per call: nvmr queues shell statements in a per-shell file (truncated by the shell, no mktemp/rm).
    __nvm_ef="$NVM_DIR/.cache/eval.$$"
  else
    __nvm_tmp=1
    if ! __nvm_ef="$(command mktemp "${TMPDIR:-/tmp}/nvm-eval.XXXXXX" 2>/dev/null)"; then
      # $TMPDIR may be unset, bogus or point at a read-only mount with /tmp still usable.
      __nvm_ef="$(command mktemp "/tmp/nvm-eval.XXXXXX" 2>/dev/null)" || {
        nvm_err 'nvm: could not create a temporary eval file (mktemp failed; check $TMPDIR)'
        unset __nvm_tmp
        return 1
      }
    fi
  fi
  __nvm_shell=${NVM_SHELL-}
  if [ -z "$__nvm_shell" ]; then
    if [ -n "${ZSH_VERSION-}" ]; then __nvm_shell=zsh
    else __nvm_shell=bash; fi
  fi
  NVM_EVAL_FILE="$__nvm_ef" NVM_SHELL="$__nvm_shell" \
    command "${NVMR_EXE:-$NVM_DIR/nvmr}" "$@"
  __nvm_rc=$?
  unset __nvm_shell
  if [ -s "$__nvm_ef" ]; then . "$__nvm_ef"; : >|"$__nvm_ef"; fi
  if [ -n "$__nvm_tmp" ]; then command rm -f "$__nvm_ef"; fi
  unset __nvm_tmp
  return $__nvm_rc
}

# --- helpers that upstream recipes (cdnvm, bash_completion, nvm-exec) call ---
nvm_echo() { command printf %s\\n "$*" 2>/dev/null; }
nvm_err() { nvm_echo "$@" >&2; }
nvm_has() { type "${1-}" >/dev/null 2>&1; }
nvm_find_up() {
  __nvm_d="${PWD}"
  while [ "${__nvm_d}" != "" ] && [ ! -f "${__nvm_d}/${1-}" ]; do __nvm_d=${__nvm_d%/*}; done
  nvm_echo "${__nvm_d}"
  unset __nvm_d
}
nvm_find_nvmrc() {
  __nvm_d="$(nvm_find_up '.nvmrc')"
  if [ -e "${__nvm_d}/.nvmrc" ]; then nvm_echo "${__nvm_d}/.nvmrc"; fi
  unset __nvm_d
}
# Directory-change hook. The common no-.nvmrc case can stay in the shell when
# there is no default, or when an exact default version is already first on PATH.
nvm_auto_cd() {
  if [ -n "${ZSH_VERSION-}" ]; then
    setopt local_options null_glob
  fi
  __nvm_cd_d=$PWD
  while :; do
    if [ -f "$__nvm_cd_d/.nvmrc" ]; then
      unset __nvm_cd_d
      nvm __auto cd >/dev/null
      return $?
    fi
    [ "$__nvm_cd_d" = / ] && break
    __nvm_cd_d=${__nvm_cd_d%/*}
    [ -n "$__nvm_cd_d" ] || __nvm_cd_d=/
  done
  unset __nvm_cd_d
  [ -f "$NVM_DIR/alias/default" ] || return 0
  IFS= read -r __nvm_cd_v <"$NVM_DIR/alias/default" || __nvm_cd_v=
  case $__nvm_cd_v in
    v[0-9]*.[0-9]*.[0-9]*)
      __nvm_cd_numbers=${__nvm_cd_v#v}
      __nvm_cd_major=${__nvm_cd_numbers%%.*}
      __nvm_cd_numbers=${__nvm_cd_numbers#*.}
      __nvm_cd_minor=${__nvm_cd_numbers%%.*}
      __nvm_cd_patch=${__nvm_cd_numbers#*.}
      case "$__nvm_cd_major:$__nvm_cd_minor:$__nvm_cd_patch" in
        *[!0-9:]*|:*|*::*|*:) ;;
        *)
          if [ "${NVM_BIN-}" = "$NVM_DIR/versions/node/$__nvm_cd_v/bin" ] &&
             [ -f "$NVM_BIN/node" ]; then
            case $PATH in "$NVM_BIN":*)
              unset __nvm_cd_v __nvm_cd_numbers __nvm_cd_major __nvm_cd_minor __nvm_cd_patch
              return 0 ;;
            esac
          fi ;;
      esac ;;
  esac
  # A major-only default is also unambiguous when only one version of that
  # major is installed across node and io.js. This is common for `default 22`.
  __nvm_cd_major=${__nvm_cd_v#v}
  case $__nvm_cd_major in
    ''|*[!0-9]*) ;;
    *)
      if [ -n "${NVM_BIN-}" ] && [ -f "$NVM_BIN/node" ]; then
        case $PATH in "${NVM_BIN-}":*)
          __nvm_cd_only=
          for __nvm_cd_candidate in "$NVM_DIR"/versions/node/v"$__nvm_cd_major".* "$NVM_DIR"/versions/io.js/v"$__nvm_cd_major".*; do
            [ -d "$__nvm_cd_candidate" ] || continue
            if [ "$__nvm_cd_candidate" != "${NVM_BIN%/bin}" ]; then
              __nvm_cd_only=other
              break
            fi
            __nvm_cd_only=current
          done
          if [ "$__nvm_cd_only" = current ]; then
            unset __nvm_cd_v __nvm_cd_numbers __nvm_cd_major __nvm_cd_minor __nvm_cd_patch __nvm_cd_only __nvm_cd_candidate
            return 0
          fi ;;
        esac
      fi ;;
  esac
  unset __nvm_cd_v __nvm_cd_numbers __nvm_cd_major __nvm_cd_minor __nvm_cd_patch __nvm_cd_only __nvm_cd_candidate
  nvm __auto cd >/dev/null
}
nvm_ls_current() { command "${NVMR_EXE:-$NVM_DIR/nvmr}" current; }
nvm_version() { command "${NVMR_EXE:-$NVM_DIR/nvmr}" version "$@"; }
nvm_ls() { command "${NVMR_EXE:-$NVM_DIR/nvmr}" __ls "$@"; }
nvm_rc_version() {
  __nvm_o="$(command "${NVMR_EXE:-$NVM_DIR/nvmr}" __rcversion)"; __nvm_r=$?
  if [ $__nvm_r -ne 0 ]; then
    if [ $__nvm_r -eq 1 ]; then nvm_err 'No .nvmrc file found'; else nvm_err 'invalid .nvmrc!'; fi
    unset __nvm_o __nvm_r; return 1
  fi
  NVM_RC_VERSION="$(nvm_echo "${__nvm_o}" | command sed -n 2p)"
  if [ -z "${NVM_SILENT-}" ]; then nvm_echo "Found '$(nvm_echo "${__nvm_o}" | command sed -n 1p)' with version <${NVM_RC_VERSION}>"; fi
  nvm_echo "${NVM_RC_VERSION}" >&3 2>/dev/null || true
  unset __nvm_o __nvm_r
}

# --- lazy mode (spec §9.3) ---
__nvm_lazy_load() {
  unset __NVM_LAZY_PENDING
  __nvm_lazy_list="${NVM_LAZY_CMDS:-node npm npx corepack yarn pnpm} "
  while [ -n "$__nvm_lazy_list" ]; do
    __nvm_c="${__nvm_lazy_list%% *}"
    __nvm_lazy_list="${__nvm_lazy_list#* }"
    [ -n "$__nvm_c" ] || continue
    unset -f "$__nvm_c" 2>/dev/null
  done
  unset __nvm_c __nvm_lazy_list
  nvm __auto use >/dev/null 2>&1
}
__nvm_lazy_stub() {
  __nvm_lazy_load
  command "$@"
}

# --- startup ---
__nvm_mode=use
for __nvm_a in "$@"; do
  case "$__nvm_a" in
    --no-use) __nvm_mode=none ;;
    --install) __nvm_mode=install ;;
    --lazy) NVM_LAZY=1 ;;
  esac
done
case "$__nvm_mode" in
  none) ;;
  install) nvm __auto install >/dev/null ;;
  use)
    if [ -n "${NVM_LAZY-}" ]; then
      if [ -n "${NVM_LAZY_PATH-}" ] && [ -r "$NVM_DIR/alias/default" ]; then
        read -r __nvm_v <"$NVM_DIR/alias/default" 2>/dev/null
        case "$__nvm_v" in
          v*.*.*) [ -x "$NVM_DIR/versions/node/$__nvm_v/bin/node" ] && PATH="$NVM_DIR/versions/node/$__nvm_v/bin:$PATH" && export PATH NVM_BIN="$NVM_DIR/versions/node/$__nvm_v/bin" ;;
          *) __NVM_LAZY_PENDING=1 ;;
        esac
        unset __nvm_v
      else
        __NVM_LAZY_PENDING=1
      fi
      if [ -n "${__NVM_LAZY_PENDING-}" ]; then
        __nvm_lazy_list="${NVM_LAZY_CMDS:-node npm npx corepack yarn pnpm} "
        while [ -n "$__nvm_lazy_list" ]; do
          __nvm_c="${__nvm_lazy_list%% *}"
          __nvm_lazy_list="${__nvm_lazy_list#* }"
          [ -n "$__nvm_c" ] || continue
          eval "${__nvm_c}() { __nvm_lazy_stub ${__nvm_c} \"\$@\"; }"
        done
        unset __nvm_c __nvm_lazy_list
      fi
    else
      nvm __auto use >/dev/null
    fi
    ;;
esac
unset __nvm_mode __nvm_a
