#!/bin/sh
# Installs native nvm into $NVM_DIR (default ~/.nvm, or $XDG_CONFIG_HOME/nvm when XDG_CONFIG_HOME is set)
# and adds the same profile lines upstream's installer adds, so existing setups keep working.
#
#   NVMR_BUNDLE=<dir>   directory containing nvm.sh nvmr nvmr-fetch nvm-exec bash_completion nvm.fish
#   NVMR_URL=<url>      or a base URL serving nvmr-<os>-<arch>.tar.gz
#   NVM_DIR, PROFILE        same meaning as upstream install.sh (PROFILE=/dev/null leaves profiles alone)
set -eu

nvm_default_dir() {
  if [ -n "${XDG_CONFIG_HOME-}" ]; then printf %s "${XDG_CONFIG_HOME}/nvm"; else printf %s "${HOME}/.nvm"; fi
}
NVM_DIR="${NVM_DIR:-$(nvm_default_dir)}"
mkdir -p "$NVM_DIR"

os="$(uname -s | tr '[:upper:]' '[:lower:]')"
arch="$(uname -m)"
case "$arch" in x86_64 | amd64) arch=x86_64 ;; aarch64 | arm64) arch=aarch64 ;; esac

if [ -n "${NVMR_BUNDLE-}" ]; then
  src="$NVMR_BUNDLE"
elif [ -n "${NVMR_URL-}" ]; then
  src="$(mktemp -d)"
  trap 'rm -rf "$src"' EXIT
  trap 'rm -rf "$src"; exit 130' INT
  trap 'rm -rf "$src"; exit 143' TERM
  curl -fsSL "${NVMR_URL}/nvmr-${os}-${arch}.tar.gz" | tar -xz -C "$src"
else
  echo "install.sh: set NVMR_BUNDLE or NVMR_URL" >&2
  exit 1
fi

files="nvm.sh nvmr nvmr-fetch nvm-exec bash_completion nvm.fish"
# Check the whole bundle first so a broken one never leaves a half-updated install.
for f in $files; do
  [ -f "$src/$f" ] || { echo "install.sh: missing $src/$f" >&2; exit 1; }
done
for f in $files; do
  cp "$src/$f" "$NVM_DIR/$f.new.$$"
  case "$f" in nvmr | nvmr-fetch | nvm-exec) chmod +x "$NVM_DIR/$f.new.$$" ;; esac
  mv "$NVM_DIR/$f.new.$$" "$NVM_DIR/$f"
done

# Profile detection (same order as upstream)
profile="${PROFILE-}"
if [ -z "$profile" ]; then
  case "${SHELL-}" in
    */bash) for p in "$HOME/.bashrc" "$HOME/.bash_profile"; do [ -f "$p" ] && profile="$p" && break; done ;;
    */zsh) for p in "${ZDOTDIR:-$HOME}/.zshrc" "${ZDOTDIR:-$HOME}/.zprofile"; do [ -f "$p" ] && profile="$p" && break; done ;;
  esac
  if [ -z "$profile" ]; then
    for p in .profile .bashrc .bash_profile .zprofile .zshrc; do [ -f "$HOME/$p" ] && profile="$HOME/$p" && break; done
  fi
fi

case "$NVM_DIR" in "$HOME"/*) export_dir="\$HOME/${NVM_DIR#"$HOME"/}" ;; *) export_dir="$NVM_DIR" ;; esac
if [ -n "$profile" ] && [ "$profile" != /dev/null ]; then
  if ! grep -qs 'nvm.sh' "$profile"; then
    {
      printf '\n'
      printf 'export NVM_DIR="%s"\n' "$export_dir"
      printf '[ -s "$NVM_DIR/nvm.sh" ] && \\. "$NVM_DIR/nvm.sh"  # This loads nvm\n'
      printf '[ -s "$NVM_DIR/bash_completion" ] && \\. "$NVM_DIR/bash_completion"  # This loads nvm bash_completion\n'
    } >>"$profile"
    echo "=> nvm source string appended to $profile"
  else
    echo "=> nvm source string already in $profile"
  fi
elif [ "$profile" != /dev/null ]; then
  echo "=> Profile not found. Add this to your shell profile:"
  printf '   export NVM_DIR="%s"\n   [ -s "$NVM_DIR/nvm.sh" ] && \\. "$NVM_DIR/nvm.sh"\n' "$export_dir"
fi

# fish: conf.d integration
if command -v fish >/dev/null 2>&1; then
  fdir="${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d"
  fish_dir="$(NVM_DIR="$NVM_DIR" fish -N -c 'string escape -- "$NVM_DIR"')"
  if mkdir -p "$fdir" \
    && { printf 'set -gx NVM_DIR %s\n' "$fish_dir"; cat "$NVM_DIR/nvm.fish"; } >"$fdir/nvm.fish.new.$$" \
    && mv "$fdir/nvm.fish.new.$$" "$fdir/nvm.fish"; then
    echo "=> fish integration installed to $fdir/nvm.fish"
  fi
fi
echo "=> nvm installed in $NVM_DIR. Open a new terminal or run: . \"$NVM_DIR/nvm.sh\""
