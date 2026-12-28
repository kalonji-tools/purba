## Probe 4: the tests of the second round, on the code before it

The tests are those of `90b877d1`. The wheels are of `b92a0915`, which is `main` before this pull request, and of `d8cdf74a`, whose code is that of `d9c82da2`. On Linux.

```console
$ bats --print-output-on-failure -f '10 seconds after a first|calls purba.s _main|each pair of interrupts' tests/interrupt.bats
```

On the wheel of `d8cdf74a`, CPython 3.12.15:

```text
1..3
not ok 1 10 seconds after a first SIGHUP, a load, a test, a cleanup and a zygote that still run end
# (in test file tests/interrupt.bats, line 1250)
#   `[[ "$(<took)" =~ ^(9|1[01])$ ]] || false' failed
not ok 2 a program that calls purba's _main outlives the 10 seconds, and its next SIGHUP ends it
# (in test file tests/interrupt.bats, line 1276)
#   `diff -u - <(printf '%s\n' "${output}") <<'LINES'' failed
# @@ -1,3 +1,2 @@
#  test_host.py::test_one interrupted
#  1 case: 1 interrupted
# -the program goes on
# Last output:
# test_host.py::test_one interrupted
# 1 case: 1 interrupted
# Last stderr:
# purba: interrupt: SIGHUP; a second interrupt exits at once
ok 3 each pair of interrupts but two SIGHUPs ends purba at once by the second
```

Line 1250 checks the time to the end of purba. The three other cases of that test, a load, a test and a cleanup, end in time. CPython 3.13.13 and 3.14.4 give the same output.

On the wheel of `b92a0915`, CPython 3.12.15:

```text
1..3
not ok 1 10 seconds after a first SIGHUP, a load, a test, a cleanup and a zygote that still run end
# (in test file tests/interrupt.bats, line 1245)
#   `diff -u - err <<LINES' failed
# @@ -1,2 +1,3 @@
# +purba lived 30 seconds after the last signal
#  purba: interrupt: SIGHUP; a second interrupt exits at once
# -purba ended by SIGHUP
# +purba ended by SIGKILL
ok 2 a program that calls purba's _main outlives the 10 seconds, and its next SIGHUP ends it
ok 3 each pair of interrupts but two SIGHUPs ends purba at once by the second
```

So the test of `_main` checks a behaviour that the first code of this pull request took from `main`.

### A closed prompt, with libedit and with GNU readline

No purba runs here. `prompt.py` opens a terminal, starts a plain Python that waits at `input()`, closes the terminal, and waits up to 5 s. A SIGHUP raises `KeyboardInterrupt` in that Python, as it does in a test. It ran three times on each Python:

```python
import os, pty, sys, time

CHILD = """
import readline, signal, sys
def up(*a): raise KeyboardInterrupt
signal.signal(signal.SIGHUP, up)
try: input("(Pdb) ")
except BaseException: pass
"""
import subprocess
doc = subprocess.run([sys.argv[1], "-c", "import readline, sys; print(sys.version.split()[0], 'libedit' if 'libedit' in readline.__doc__ else 'GNU readline')"], capture_output=True, text=True).stdout.strip()
for _ in range(3):
    pid, fd = pty.fork()
    if pid == 0:
        os.execv(sys.argv[1], [sys.argv[1], "-c", CHILD])
    seen = b""
    while b"(Pdb) " not in seen:
        seen += os.read(fd, 1000)
    time.sleep(0.5)
    os.close(fd)
    start = time.monotonic()
    while os.waitpid(pid, os.WNOHANG)[0] == 0:
        if time.monotonic() - start > 5:
            cpu = sum(map(int, open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()[11:13])) / os.sysconf("SC_CLK_TCK")
            os.kill(pid, 9); os.waitpid(pid, 0)
            print(f"{doc}: lives on after 5 s, with {cpu:.1f} s of CPU time")
            break
        time.sleep(0.01)
    else:
        print(f"{doc}: ends after {time.monotonic() - start:.2f} s")
```

```text
3.12.15 libedit: lives on after 5 s, with 5.0 s of CPU time
3.12.15 libedit: lives on after 5 s, with 5.0 s of CPU time
3.12.15 libedit: lives on after 5 s, with 5.0 s of CPU time
3.13.13 libedit: lives on after 5 s, with 5.0 s of CPU time
3.13.13 libedit: lives on after 5 s, with 5.0 s of CPU time
3.13.13 libedit: lives on after 5 s, with 5.0 s of CPU time
3.14.4 libedit: lives on after 5 s, with 5.0 s of CPU time
3.14.4 libedit: lives on after 5 s, with 5.0 s of CPU time
3.14.4 libedit: lives on after 5 s, with 5.0 s of CPU time
3.13.18 GNU readline: ends after 0.04 s
3.13.18 GNU readline: ends after 0.03 s
3.13.18 GNU readline: ends after 0.03 s
3.14.11 GNU readline: ends after 0.03 s
3.14.11 GNU readline: ends after 0.03 s
3.14.11 GNU readline: ends after 0.03 s
```

The Pythons with libedit are those of `uv`. The Pythons with GNU readline are those of Nix.
