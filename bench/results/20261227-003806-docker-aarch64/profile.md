# Profile

## Binaries

```
-rwxr-xr-x 1 root root   8436728 Mar  5  2026 /work/root/bin/fnm
-rwxr-xr-x 1 root root 155149208 Dec 26 23:33 /work/root/bin/mise
-rwxr-xr-x 1 root root    790808 Dec 26 23:29 /work/root/nvmr/nvmr
-rwxr-xr-x 1 root root   1970560 Dec 26 23:29 /work/root/nvmr/nvmr-fetch
-rwxr-xr-x 1 root root  49144152 Oct 22 06:20 /work/root/proto/bin/proto
-rwxr-xr-x 1 root root    615096 Oct 22 06:20 /work/root/proto/bin/proto-shim
/work/root/nvmr/nvmr: ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, BuildID[sha1]=96ca38a35caf4c5e4c0a18c9f37bb2d9336ddd3b, stripped
not a dynamic executable
```

## Processes and syscalls (strace -f, bash)

| case | execve | forks | syscalls |
|---|---:|---:|---:|
| nvm: source + use | 21 | 125 | 16343 |
| nvm: source + ls (102 versions) | 135 | 462 | 469761 |
| nvm: startup with auto-use | 23 | 170 | 19159 |
| nvmr: source + use | 2 | 1 | 2184 |
| nvmr: source + ls (102 versions) | 3 | 2 | 3959 |
| nvmr: startup with auto-use | 2 | 1 | 2197 |
| fnm: startup (env --use-on-cd) | 2 | 1 | 422 |
| fnm: startup + use | 3 | 2 | 616 |
| nvmr: two no-change cds | 2 | 1 | 2317 |
| fnm: two no-change cds | 2 | 1 | 437 |
| fnm recursive: two no-change cds | 4 | 3 | 973 |
| bare bash | 1 | 0 | 173 |
| mise: startup with activation | 3 | 6 | 3117 |
| mise: ls (102 versions) | 4 | 8 | 7038 |
| proto: startup with activation | 3 | 8 | 3642 |
| proto: startup with shim | 1 | 0 | 174 |

Programs executed by upstream `nvm use`: sed 8, awk 6, grep 4, tr 3, uname 3, tail 2, ls 2, bash 1, find 1, sort 1, npm 1, node 1

## `nvmr __auto use` syscall summary

```
% time     seconds  usecs/call     calls    errors syscall
------ ----------- ----------- --------- --------- ----------------
  0.00    0.000000           0         1           getcwd
  0.00    0.000000           0         4           fcntl
  0.00    0.000000           0        10         6 openat
  0.00    0.000000           0         4           close
  0.00    0.000000           0         4           getdents64
  0.00    0.000000           0         4           read
  0.00    0.000000           0         1           ppoll
  0.00    0.000000           0        18        14 newfstatat
  0.00    0.000000           0         2           fstat
  0.00    0.000000           0         1           set_tid_address
  0.00    0.000000           0         2           sigaltstack
  0.00    0.000000           0         6           rt_sigaction
  0.00    0.000000           0         1           rt_sigprocmask
  0.00    0.000000           0         2           brk
  0.00    0.000000           0         4           munmap
  0.00    0.000000           0         1           execve
  0.00    0.000000           0         9           mmap
  0.00    0.000000           0         1           mprotect
  0.00    0.000000           0         1           getrandom
------ ----------- ----------- --------- --------- ----------------
100.00    0.000000           0        76        20 total
```

## perf stat (`nvmr current`, 50 runs)

```
Performance counter stats for '/work/root/nvmr/nvmr current' (50 runs):

              0.17 msec task-clock:u                     #    0.692 CPUs utilized            ( +-  7.09% )
                 0      context-switches:u               #    0.000 /sec                   
                21      page-faults:u                    #  139.228 K/sec                    ( +-  0.46% )

         0.0002405 +- 0.0000153 seconds time elapsed  ( +-  6.35% )
```

## Peak RSS

| command | max RSS |
|---|---:|
| nvmr current | 660 KB |
| nvmr ls (102) | 660 KB |
| fnm ls | 2328 KB |
| fnm ls (102) | 2328 KB |
