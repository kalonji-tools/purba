## Probe 3: the change, and real terminals that close

The head is `d8cdf74a`. On Linux.

### The gates

| what ran | result |
|---|---|
| the wheel suite, all 38 files of `tests`, on CPython 3.12.15 | 592 ok, 0 not ok |
| `tests/interrupt.bats`, on CPython 3.13.13 and 3.14.4 | 71 ok, 0 not ok, on each |
| `mise run test:rust` | exit 0 |
| `mise run lint` | exit 0 |

The files of the wheel suite ran side by side, each with `bats --print-output-on-failure`, on a wheel of the head and one with the feature `fault`. macOS did not run.

### A terminal closes

`closed.py` of [the spec](https://github.com/kalonji-tools/purba/issues/1880#issuecomment-8139256421) opens a terminal, starts purba in it with or without a shell, closes it, and waits up to 14 s for purba, the zygote and the test's process to end. The wheels are of `b92a0915` and of the head, on CPython 3.12.15.

| the test | started from | `b92a0915` | `d8cdf74a` |
|---|---|---|---|
| waits at `pdb` | no shell | 3 of 3 runs live on | 3 of 3 end after 10.0 s |
| waits at `pdb` | bash | 2 of 3 live on, 1 is killed at once | 3 of 3 end after 10.0 s |
| waits at `pdb` | zsh | 1 of 3 lives on, 2 are killed at once | 3 of 3 end after 10.0 s |
| `time.sleep`, and a `finally` of 1 s | no shell | the `finally` ends in 3 of 3 | in 3 of 3 |
| `time.sleep`, and a `finally` of 1 s | bash | the `finally` ends in 0 of 3 | in 3 of 3 |
| `time.sleep`, and a `finally` of 1 s | zsh | the `finally` ends in 0 of 3 | in 3 of 3 |
| one long call in C | no shell | 1 of 1 lives on | 1 of 1 ends after 10.0 s |

On 3.13.13 and 3.14.4, one run each of `pdb` with no shell and of the `finally` from bash gave the same.

At the `pdb` prompt, the `finally` of the test ran in none of these runs, on either wheel.

### Two SIGHUPs from one terminal

`strace -f -e trace=none -e signal=HUP,KILL` on the wheel of `b92a0915`, started from an interactive bash. The numbers of the processes are replaced by their names, and `…` by the rest of a line:

```text
test --- SIGHUP {si_signo=SIGHUP, si_code=SI_USER, si_pid=bash} ---
zygote --- SIGHUP {si_signo=SIGHUP, si_code=SI_USER, si_pid=bash} ---
purba --- SIGHUP {si_signo=SIGHUP, si_code=SI_USER, si_pid=bash} ---
test --- SIGHUP {si_signo=SIGHUP, si_code=SI_USER, si_pid=purba} ---
zygote --- SIGHUP {si_signo=SIGHUP, si_code=SI_KERNEL} ---
purba --- SIGHUP {si_signo=SIGHUP, si_code=SI_KERNEL} ---
purba --- SIGHUP {si_signo=SIGHUP, si_code=SI_TKILL, si_pid=purba} ---
zygote +++ killed by SIGKILL +++
test +++ killed by SIGKILL +++
purba +++ killed by SIGHUP +++
```

purba gets one SIGHUP from bash (`SI_USER`) and one from the kernel (`SI_KERNEL`). At the second one, it kills the test.

### The loop at the prompt

`strace -D -ff` on the test's process, which waits at `pdb` on the wheel of `b92a0915`, with no shell. The loop goes on until the probe kills the process:

```text
read(0, "", 1)          = 0
pselect6(1, [0], NULL, NULL, NULL, NULL) = 1 (in [0])
read(0, "", 1)          = 0
pselect6(1, [0], NULL, NULL, NULL, NULL) = 1 (in [0])
--- SIGHUP {si_signo=SIGHUP, si_code=SI_USER, si_pid=purba} ---
ioctl(0, TCSETSW2, …
--- SIGHUP {si_signo=SIGHUP, si_code=SI_TKILL, si_pid=test} ---
read(0, "", 1)          = 0
pselect6(1, [0], NULL, NULL, NULL, NULL) = 1 (in [0])
read(0, "", 1)          = 0
pselect6(1, [0], NULL, NULL, NULL, NULL) = 1 (in [0])
read(0, "", 1)          = 0
```
