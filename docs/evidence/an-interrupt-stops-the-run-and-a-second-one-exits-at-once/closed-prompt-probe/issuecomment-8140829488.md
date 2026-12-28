## Probe 7: the last test on the code before it, and four facts that the record needs

The test is that of `22a10dc8`. The wheels are of `8f0849d5`, whose code is that of `cb1de16b`, and of `b92a0915`. On Linux, CPython 3.12.15.

### A program that calls `_main` again

```console
$ bats --print-output-on-failure -f 'calls purba.s _main' tests/interrupt.bats
```

On the wheel of `8f0849d5`:

```text
1..1
not ok 1 a program that calls purba's _main outlives the 10 seconds, and its next SIGHUP ends it
# (in test file tests/interrupt.bats, line 1303)
#   `diff -u - during/out <<'LINES'' failed
# @@ -1,5 +1,4 @@
#  test_host.py::test_one interrupted
#  1 case: 1 interrupted
# -its own alarm
#  the program goes on
#  exit 129
```

CPython 3.13.13 and 3.14.4 give the same output. On the wheel of `b92a0915`:

```text
1..1
ok 1 a program that calls purba's _main outlives the 10 seconds, and its next SIGHUP ends it
```

### A SIGHUP that reaches only the test's process

```python
import os, signal, time
from pathlib import Path


def test_one() -> None:
    try:
        os.kill(os.getpid(), signal.SIGHUP)
        time.sleep(3)
    finally:
        time.sleep(15)
        Path("finally").touch()
```

On the wheel of `b92a0915`:

```text
purba: interrupt: SIGHUP; a second interrupt exits at once
test_self.py::test_one interrupted
1 case: 1 interrupted
ended after 15.1 s, code -1; the finally ended
```

On the wheel of `8f0849d5`:

```text
purba: interrupt: SIGHUP; a second interrupt exits at once
test_self.py::test_one interrupted
1 case: 1 interrupted
ended after 15.1 s, code -1; the finally ended
```

purba learns of that SIGHUP only when the test's process ends. So this `finally` of 15 s is not cut.

### One SIGTERM, and a test in C code

The test calls `hashlib.pbkdf2_hmac("sha256", b"a", b"b", 600_000_000)`. The process group gets one SIGTERM. On both wheels, the output is:

```text
purba: interrupt: SIGTERM; a second interrupt exits at once
lives on after 20 s
```

### A closed prompt under `strace`

No purba runs here. A plain Python waits at `input()`, with `readline` imported and a SIGHUP handler that raises `KeyboardInterrupt`. Then its terminal closes. `strace -e trace=read,select,pselect6` shows the lines from the first SIGHUP on.

CPython 3.14.4 with libedit lives on, and repeats the last two lines until the probe kills it after 0.3 s:

```text
--- SIGHUP {si_signo=SIGHUP, si_code=SI_KERNEL} ---
--- SIGCONT {si_signo=SIGCONT, si_code=SI_KERNEL} ---
--- SIGCONT {si_signo=SIGCONT, si_code=SI_TKILL, si_pid=its own} ---
--- SIGHUP {si_signo=SIGHUP, si_code=SI_TKILL, si_pid=its own} ---
read(0, "", 1)                          = 0
pselect6(1, [0], NULL, NULL, NULL, NULL) = 1 (in [0])
read(0, "", 1)                          = 0
pselect6(1, [0], NULL, NULL, NULL, NULL) = 1 (in [0])
read(0, "", 1)                          = 0
pselect6(1, [0], NULL, NULL, NULL, NULL) = 1 (in [0])
```

CPython 3.14.11 with GNU readline ends:

```text
--- SIGHUP {si_signo=SIGHUP, si_code=SI_KERNEL} ---
--- SIGCONT {si_signo=SIGCONT, si_code=SI_KERNEL} ---
pselect6(1, [0], NULL, NULL, NULL, {sigmask=[], sigsetsize=8}) = 1 (in [0])
read(0, "", 1)                          = 0
```

CPython 3.12.15 with libedit does as 3.14.4 does. CPython 3.13.18 with GNU readline does as 3.14.11 does.
