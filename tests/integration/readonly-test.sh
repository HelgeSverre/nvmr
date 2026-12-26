#!/bin/bash
# Read-only NVM_DIR as a non-root user: use/current/ls must still work (eval file falls back to mktemp).
id u >/dev/null 2>&1 || useradd -m u
rm -rf /tmp/ro; mkdir -p /tmp/ro/versions/node/v20.11.0/bin /tmp/ro/alias
printf '#!/bin/sh\necho v20.11.0\n' > /tmp/ro/versions/node/v20.11.0/bin/node; chmod +x /tmp/ro/versions/node/v20.11.0/bin/node
echo 20 > /tmp/ro/alias/default; chmod -R a-w /tmp/ro; chmod a+rx /tmp/ro
cp /src/nvm.sh /tmp/nvm-ro.sh; cp /src/nvm.fish /tmp/nvm-ro.fish; cp /src/target/release/nvmr /tmp/nvmr-ro; chmod a+rx /tmp/nvm-ro.sh /tmp/nvm-ro.fish /tmp/nvmr-ro
su u -c 'export NVM_DIR=/tmp/ro NVMR_EXE=/tmp/nvmr-ro; . /tmp/nvm-ro.sh; echo "auto: $(command -v node)"; nvm use 20; echo "after use: $(command -v node) bin=$NVM_BIN"; nvm deactivate >/dev/null; echo "deact: $(command -v node || echo none)"; nvm uninstall 20 >/dev/null 2>&1; echo "ro-uninstall rc=$?"; nvm cache clear; echo rc=$?; ls -a /tmp/ro | tr "\n" " "; echo' 2>&1
su u -c 'env NVM_DIR=/tmp/ro NVMR_EXE=/tmp/nvmr-ro fish -N -c "source /tmp/nvm-ro.fish; nvm use 20 >/dev/null; echo fish-ro: (command -v node) bin=\$NVM_BIN"' 2>&1
