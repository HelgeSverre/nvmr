# Benchmark report (docker cpuset=2,3 mem=2g, 2026-12-26T23:38:56+0000)

- git `v0.1.3-2-g6f2be73`, seed 20261022, 3 rounds
- aarch64, 12 CPUs, Linux-7.3.7-orbstack-aarch64-with-glibc2.36
- cgroup: {'/sys/fs/cgroup/cpu.max': 'max 100000', '/sys/fs/cgroup/cpuset.cpus.effective': '2-3', '/sys/fs/cgroup/memory.max': '2147483648'}
- hyperfine 1.20.0; bash `GNU bash, version 5.2.15(1)-release (aarch64-unknown-linux-gnu)`; `zsh 5.9 (aarch64-unknown-linux-gnu)`; fnm `fnm 1.39.0`; nvm v0.40.8; nvmr `0.40.8`; mise `2026.11.3 linux-arm64 (2026-11-06)`; proto `proto 0.63.2`
- load average before/after: [1.72, 1.9, 1.25] / [1.95, 1.98, 1.79]

Per-operation numbers are loop totals minus the same shell's startup, divided by the operation count; `±` is the summed MAD of both, per operation: differences below it are not resolved. `min` is the min over every run of every round; `median` is the median of the per-round medians. Times in ms.

## Shell startup overhead (config minus bare shell)

`nvm-cd`/`nvmr-cd` add upstream's README auto-switch recipe; `nvmr-autocd` uses nvmr's one-process hook; `fnm` uses the default local `fnm env --use-on-cd`; `fnm-recursive` enables parent lookup; `mise` uses `mise activate` with documented `.nvmrc` support; `proto-activate` uses `proto activate --no-shim --config-mode all`; `proto-shim` adds its shim directory.

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `startup/bash/bare` | – | – | – | 0.39 | 0.55 | 900 | 494% |
| `startup/bash/bare-node` | 0.05 | 0.81 | 0.93 | 0.43 | 1.36 | 900 | 211% |
| `startup/bash/nvm` | 119 | 180 | 21.69 | 119 | 181 | 35 | 331% |
| `startup/bash/nvm-nouse` | 7.92 | 22.01 | 9.20 | 8.30 | 22.56 | 435 | 383% |
| `startup/bash/nvm-cd` | 265 | 610 | 150 | 266 | 610 | 19 | 76% |
| `startup/bash/nvmr` | 0.98 | 3.01 | 2.05 | 1.36 | 3.56 | 900 | 308% |
| `startup/bash/nvmr-nouse` | 0.55 | 1.22 | 0.72 | 0.94 | 1.77 | 900 | 111% |
| `startup/bash/nvmr-cd` | 4.02 | 13.91 | 1.36 | 4.40 | 14.46 | 551 | 467% |
| `startup/bash/nvmr-autocd` | 2.23 | 3.78 | 0.71 | 2.61 | 4.32 | 900 | 24% |
| `startup/bash/nvmr-lazypath` | 0.29 | 0.51 | 0.49 | 0.67 | 1.06 | 900 | 99% |
| `startup/bash/nvmr-lazypath-autocd` | 0.50 | 1.60 | 1.25 | 0.88 | 2.15 | 900 | 154% |
| `startup/bash/fnm` | 1.44 | 4.42 | 1.86 | 1.82 | 4.97 | 788 | 108% |
| `startup/bash/fnm-recursive` | 0.69 | 2.64 | 1.71 | 1.07 | 3.18 | 900 | 124% |
| `startup/bash/mise` | 6.78 | 13.89 | 1.45 | 7.17 | 14.44 | 538 | 384% |
| `startup/bash/proto-activate` | 29.93 | 61.85 | 23.71 | 30.32 | 62.40 | 193 | 159% |
| `startup/bash/proto-shim` | -0.05 | -0.01 | 0.32 | 0.33 | 0.53 | 900 | 156% |
| `startup/zsh/bare` | – | – | – | 0.75 | 1.42 | 900 | 148% |
| `startup/zsh/bare-node` | -0.07 | 0.22 | 1.18 | 0.68 | 1.63 | 900 | 117% |
| `startup/zsh/nvm` | 653 | 945 | 246 | 653 | 947 | 15 | 217% |
| `startup/zsh/nvm-nouse` | 101 | 125 | 12.53 | 102 | 127 | 55 | 70% |
| `startup/zsh/nvm-cd` | 354 | 1335 | 399 | 355 | 1337 | 18 | 157% |
| `startup/zsh/nvmr` | 1.28 | 4.23 | 3.00 | 2.02 | 5.64 | 604 | 146% |
| `startup/zsh/nvmr-nouse` | 0.41 | 0.85 | 1.25 | 1.15 | 2.27 | 900 | 135% |
| `startup/zsh/nvmr-cd` | 6.83 | 13.76 | 3.70 | 7.58 | 15.18 | 421 | 419% |
| `startup/zsh/nvmr-autocd` | 1.89 | 3.70 | 1.95 | 2.64 | 5.12 | 900 | 112% |
| `startup/zsh/nvmr-lazypath` | 0.11 | 1.45 | 2.15 | 0.85 | 2.87 | 900 | 126% |
| `startup/zsh/nvmr-lazypath-autocd` | 0.39 | -0.02 | 0.74 | 1.14 | 1.40 | 900 | 112% |
| `startup/zsh/fnm` | 1.86 | 2.32 | 1.28 | 2.60 | 3.73 | 900 | 70% |
| `startup/zsh/fnm-recursive` | 2.11 | 2.96 | 1.21 | 2.86 | 4.37 | 900 | 23% |
| `startup/zsh/mise` | 11.53 | 39.49 | 12.08 | 12.27 | 40.90 | 349 | 110% |
| `startup/zsh/proto-activate` | 42.04 | 66.38 | 20.03 | 42.79 | 67.80 | 60 | 86% |
| `startup/zsh/proto-shim` | 0.05 | 0.77 | 1.27 | 0.80 | 2.19 | 900 | 74% |

## `use` (switch between two installed versions)

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `use/bash/nvm` | 130 | 312 | 80.69 | 2196 | 5176 | 15 | 57% |
| `use/bash/nvmr` | 1.27 | 3.96 | 0.13 | 128 | 400 | 29 | 658% |
| `use/bash/fnm` | 0.53 | 0.67 | 0.23 | 54.80 | 72.18 | 60 | 48% |
| `use/zsh/nvm` | 134 | 267 | 167 | 2792 | 5225 | 15 | 114% |
| `use/zsh/nvmr` | 1.28 | 5.77 | 3.32 | 130 | 583 | 23 | 153% |
| `use/zsh/fnm` | 0.56 | 1.25 | 0.32 | 58.66 | 129 | 46 | 302% |

## `current`

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `current/bash/nvm` | 3.01 | 15.49 | 5.99 | 180 | 491 | 27 | 305% |
| `current/bash/nvmr` | 0.77 | 1.30 | 0.22 | 78.15 | 134 | 55 | 52% |
| `current/bash/fnm` | 0.34 | 0.39 | 0.09 | 36.22 | 43.67 | 56 | 386% |
| `current/zsh/nvm` | -11.87 | -15.05 | 18.94 | 416 | 646 | 16 | 163% |
| `current/zsh/nvmr` | 0.79 | 2.55 | 0.79 | 80.95 | 261 | 37 | 538% |
| `current/zsh/fnm` | 0.70 | 1.76 | 0.59 | 72.21 | 179 | 45 | 262% |

## `version <major>` (resolution)

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `version/bash/nvm` | 51.71 | 68.05 | 16.80 | 637 | 861 | 15 | 348% |
| `version/bash/nvmr` | 0.46 | 1.00 | 0.40 | 47.36 | 103 | 60 | 77% |
| `version/zsh/nvm` | -13.85 | 147 | 114 | 515 | 2420 | 15 | 82% |
| `version/zsh/nvmr` | 0.63 | 1.48 | 0.47 | 64.58 | 153 | 46 | 172% |

## `ls` with 102 versions installed

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `ls-many/bash/nvm` | 918 | 1368 | 528 | 996 | 1522 | 15 | 266% |
| `ls-many/bash/nvmr` | 0.82 | 1.76 | 0.69 | 10.79 | 24.37 | 392 | 55% |
| `ls-many/bash/fnm` | 1.15 | 1.75 | 0.37 | 12.73 | 20.06 | 519 | 33% |
| `ls-many/bash/mise` | 6.01 | 36.39 | 9.10 | 68.71 | 399 | 33 | 277% |
| `ls-many/zsh/nvm` | 1664 | 1771 | 374 | 1954 | 2297 | 15 | 117% |
| `ls-many/zsh/nvmr` | 0.87 | 2.33 | 1.03 | 10.57 | 30.93 | 60 | 80% |
| `ls-many/zsh/fnm` | 1.23 | 2.04 | 0.53 | 14.96 | 25.13 | 314 | 70% |
| `ls-many/zsh/mise` | 6.43 | 14.72 | 7.41 | 78.05 | 167 | 44 | 150% |

## `ls --no-alias` with 102 versions installed

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `ls-many-noalias/bash/nvmr` | 0.32 | 0.74 | 0.51 | 5.76 | 14.16 | 570 | 127% |
| `ls-many-noalias/zsh/nvmr` | 0.69 | 0.89 | 0.65 | 8.73 | 16.58 | 60 | 117% |

## direct `node -e 0` execution (shim cost included)

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `node-exec/bash/bare-node` | 22.10 | 63.43 | 30.66 | 44.63 | 128 | 157 | 176% |
| `node-exec/bash/nvmr` | 14.33 | 22.57 | 5.43 | 30.03 | 48.71 | 182 | 38% |
| `node-exec/bash/nvmr-lazypath` | 22.71 | 42.61 | 12.23 | 46.10 | 86.29 | 150 | 83% |
| `node-exec/bash/nvmr-lazypath-autocd` | 18.57 | 25.25 | 4.34 | 38.03 | 52.66 | 182 | 117% |
| `node-exec/bash/fnm` | 9.14 | 27.04 | 3.11 | 20.11 | 59.05 | 235 | 215% |
| `node-exec/bash/mise` | 13.93 | 30.49 | 12.62 | 35.03 | 75.42 | 166 | 60% |
| `node-exec/bash/proto-activate` | 31.62 | 41.13 | 18.34 | 93.55 | 145 | 150 | 11% |
| `node-exec/bash/proto-shim` | 43.04 | 94.60 | 31.77 | 86.41 | 190 | 44 | 67% |
| `node-exec/zsh/bare-node` | 22.03 | 47.83 | 12.45 | 44.75 | 97.28 | 150 | 55% |
| `node-exec/zsh/nvmr` | 11.22 | 36.16 | 12.21 | 24.46 | 77.96 | 221 | 56% |
| `node-exec/zsh/nvmr-lazypath` | 13.53 | 28.25 | 8.22 | 27.91 | 59.36 | 176 | 62% |
| `node-exec/zsh/nvmr-lazypath-autocd` | 13.03 | 38.12 | 6.14 | 27.20 | 77.63 | 60 | 64% |
| `node-exec/zsh/fnm` | 9.29 | 14.47 | 3.51 | 21.19 | 32.67 | 259 | 66% |
| `node-exec/zsh/mise` | 24.25 | 44.46 | 21.79 | 60.77 | 130 | 60 | 62% |
| `node-exec/zsh/proto-activate` | 10.38 | 32.48 | 39.67 | 63.54 | 133 | 55 | 258% |
| `node-exec/zsh/proto-shim` | 49.57 | 84.88 | 27.45 | 99.93 | 172 | 50 | 94% |

## `cd` into/out of a project with `.nvmrc` (switches each time)

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `cd-switch/bash/nvm` | 331 | 755 | 257 | 2915 | 6647 | 15 | 10% |
| `cd-switch/bash/nvmr` | 9.11 | 15.36 | 5.38 | 369 | 629 | 17 | 165% |
| `cd-switch/bash/nvmr-native` | 1.23 | 1.67 | 0.11 | 126 | 171 | 41 | 225% |
| `cd-switch/bash/nvmr-lazypath` | 1.07 | 3.13 | 0.62 | 108 | 315 | 41 | 61% |
| `cd-switch/bash/fnm` | 0.56 | 0.75 | 0.12 | 58.18 | 80.24 | 48 | 359% |
| `cd-switch/bash/fnm-recursive` | 1.04 | 2.74 | 1.26 | 105 | 277 | 42 | 130% |
| `cd-switch/bash/mise` | 12.79 | 17.20 | 3.82 | 1287 | 1734 | 15 | 68% |
| `cd-switch/zsh/nvm` | 309 | 499 | 237 | 2829 | 5326 | 15 | 37% |
| `cd-switch/zsh/nvmr` | 7.22 | 14.19 | 3.86 | 297 | 583 | 20 | 98% |
| `cd-switch/zsh/nvmr-native` | 1.09 | 2.26 | 0.61 | 111 | 232 | 38 | 191% |
| `cd-switch/zsh/nvmr-lazypath` | 0.73 | 1.48 | 0.87 | 74.40 | 150 | 150 | 340% |
| `cd-switch/zsh/fnm` | 0.51 | 1.17 | 0.48 | 54.02 | 120 | 150 | 66% |
| `cd-switch/zsh/fnm-recursive` | 0.43 | 1.25 | 0.67 | 45.65 | 129 | 49 | 182% |
| `cd-switch/zsh/mise` | 8.50 | 22.13 | 4.45 | 862 | 2254 | 15 | 61% |

## `cd` between directories without a version file

| benchmark | per-op min | per-op median | ± | total min | total median | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|---:|
| `cd-nochange/bash/nvm` | 42.13 | 142 | 57.61 | 1951 | 6302 | 15 | 98% |
| `cd-nochange/bash/nvmr` | 6.68 | 13.27 | 6.41 | 539 | 1076 | 15 | 112% |
| `cd-nochange/bash/nvmr-native` | 0.09 | 0.17 | 0.06 | 12.08 | 20.85 | 446 | 76% |
| `cd-nochange/bash/nvmr-lazypath` | 0.10 | 0.16 | 0.06 | 10.90 | 17.70 | 60 | 67% |
| `cd-nochange/bash/fnm` | -0.00 | -0.00 | 0.04 | 1.60 | 4.53 | 900 | 132% |
| `cd-nochange/bash/fnm-recursive` | 0.97 | 1.63 | 0.36 | 98.01 | 166 | 42 | 166% |
| `cd-nochange/bash/mise` | 5.13 | 17.57 | 9.04 | 520 | 1772 | 15 | 114% |
| `cd-nochange/zsh/nvm` | 3.01 | -10.16 | 13.20 | 476 | 930 | 15 | 9% |
| `cd-nochange/zsh/nvmr` | 4.16 | 14.13 | 5.06 | 340 | 1145 | 17 | 234% |
| `cd-nochange/zsh/nvmr-native` | 0.08 | 0.21 | 0.06 | 11.10 | 26.32 | 470 | 70% |
| `cd-nochange/zsh/nvmr-lazypath` | 0.06 | 0.12 | 0.04 | 6.67 | 13.62 | 701 | 94% |
| `cd-nochange/zsh/fnm` | 0.00 | 0.01 | 0.02 | 2.75 | 4.95 | 849 | 93% |
| `cd-nochange/zsh/fnm-recursive` | 1.15 | 2.78 | 0.22 | 118 | 282 | 38 | 196% |
| `cd-nochange/zsh/mise` | 15.69 | 22.82 | 3.81 | 1581 | 2323 | 15 | 37% |

## install from a loopback mirror (download + verify + extract)

| benchmark | min | p10 | median | MAD | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|
| `install/bash/nvm` | 3536 | 3547 | 4611 | 544 | 15 | 24% |
| `install/bash/nvmr` | 2106 | 2285 | 3778 | 1301 | 15 | 102% |
| `install/bash/fnm` | 1485 | 1536 | 4119 | 1628 | 15 | 96% |

## Bare process latency

| benchmark | min | p10 | median | MAD | runs | round spread |
|---|---:|---:|---:|---:|---:|---:|
| `process/nvmr-current` | 0.16 | 0.28 | 0.64 | 0.29 | 900 | 116% |
| `process/nvmr-auto-use` | 0.21 | 0.27 | 0.70 | 0.25 | 900 | 91% |
| `process/nvmr-version` | 0.10 | 0.13 | 0.28 | 0.17 | 900 | 600% |
| `process/fnm-env` | 0.42 | 0.50 | 1.62 | 0.60 | 900 | 102% |
| `process/fnm-ls` | 0.46 | 0.68 | 0.90 | 0.39 | 900 | 508% |
| `process/nvmr-ls` | 0.19 | 0.21 | 0.35 | 0.12 | 900 | 133% |
| `process/true` | 0.16 | 0.23 | 0.71 | 0.34 | 900 | 144% |
