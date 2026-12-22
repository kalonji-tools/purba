## Probe: a SIGINT sent only to a fork that reads one expectation alone

This backs the third line under "Agreed": only a signal sent to that fork's pid alone is lost.

**Head.** A wheel built from `fe562562`. From `fe562562` to `main` at `0029170f`, each hunk lies inside `mod tests` of `crates/execution/src/zygote.rs`, so the wheel runs `main`'s code.

**Harness.** purba starts in a session of its own, with SIGINT masked, as `masked INT` in `tests/interrupt.bats` does. `test_one` unmasks SIGINT, so each fork that it makes for a later expectation has it unmasked. That fork writes its pid to `marker`, and the harness sends SIGINT to that pid alone. The control sends SIGINT to purba's group.

`test_alone.py`:

```python
import os, signal, time
from pathlib import Path
TEST = []
def slow():
    if os.getpid() != TEST[0]:
        Path("marker").write_text(str(os.getpid()))
        time.sleep(3)
        Path("fork-done").touch()
    return True
def test_one():
    TEST.append(os.getpid())
    signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})
    assert 1 == 1
    assert slow() is True
def test_two():
    Path("two").touch()
    assert 2 == 2
```

`harness_target.py`:

```python
# harness.py, but the SIGINT goes only to the pid that `marker` holds, the
# alone fork that wrote it, and not to purba's group. purba starts with SIGINT
# masked, as with `masked INT` in tests/interrupt.bats.
import os, signal, subprocess, sys, time

purba, module = sys.argv[1:]
held = {signal.SIGINT}
def start():
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    signal.pthread_sigmask(signal.SIG_BLOCK, held)
child = subprocess.Popen(
    [purba, module],
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
    start_new_session=True,
    preexec_fn=start,
)
deadline = time.monotonic() + 30
while not os.path.exists("marker"):
    if time.monotonic() > deadline:
        child.kill()
        sys.exit("the test never wrote the marker")
    time.sleep(0.01)
time.sleep(0.5)
target = int(open("marker").read())
sys.stderr.write(f"[harness: SIGINT to pid {target} alone; purba is {child.pid}]\n")
os.kill(target, signal.SIGINT)
try:
    out, err = child.communicate(timeout=30)
except subprocess.TimeoutExpired:
    os.killpg(child.pid, signal.SIGKILL)
    out, err = child.communicate()
    sys.stderr.write("purba lived 30 seconds after the last signal\n")
sys.stdout.write(out.decode())
sys.stderr.write(err.decode())
code = child.returncode
sys.stderr.write(
    f"purba ended by {signal.Signals(-code).name}\n" if code < 0 else f"purba exited {code}\n"
)
```

The control, `harness.py`, is the same but for its last step: `os.killpg(child.pid, signal.SIGINT)`.

**Output.**

```
$ python harness_target.py purba test_alone.py   # wheel of fe562562
[harness: SIGINT to pid 2820982 alone; purba is 2820979]
purba exited 4
test_alone.py::test_one project error: [readings-differ] assert slow() is True holds after the expectations before it, and raises when read alone
test_alone.py::test_two passed
2 cases: 1 passed, 1 blocked; 1 project error
test_two ran: yes

$ python harness.py purba test_alone.py   # wheel of fe562562, SIGINT to purba's group
purba: interrupt: SIGINT; a second interrupt exits at once
purba ended by SIGINT
test_alone.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
test_two ran: no
```

So a SIGINT that reaches only the fork is lost: the case gets `[readings-differ]`, `test_two` runs, and purba exits 4. A SIGINT to the group reaches the test's process too, and purba ends by SIGINT.

Assisted-by: Claude:claude-opus-5-5
