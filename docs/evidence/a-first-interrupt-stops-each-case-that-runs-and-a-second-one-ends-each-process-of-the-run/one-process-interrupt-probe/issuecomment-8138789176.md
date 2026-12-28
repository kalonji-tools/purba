## Probe: what an interrupt does when one process gets it first

Post pass 1 found that [the spec](https://github.com/kalonji-tools/purba/issues/1807#issuecomment-8138418292) and [the findings](https://github.com/kalonji-tools/purba/issues/1807#issuecomment-8138085210) leave out these cases. Each ran 3 times on Linux on 2026-12-28, with CPython 3.13.13, and the 3 runs differ only in a time.

"Prototype" is the wheel of `ddf6ac74` with one process group. "`main`" is the wheel of `fbb241cc`. No commit from there to `5426435f` changes `crates/`.

| case | cases at once in the prototype | prototype | `main` |
|---|---|---|---|
| 1. the first test interrupts itself, and the second one ignores SIGINT | 4 | one Ctrl-C ends the run | not run |
| 2. the first test ignores SIGINT, and the second one interrupts itself | 4 | the second Ctrl-C ends the run | not run |
| 3. the parent masks SIGINT, a test unmasks it, and SIGINT reaches only the fork that reads one expectation alone | 1 | the test is `interrupted`, the later test is unreached, and purba dies by SIGINT | `[readings-differ]`, the later test passes, and purba exits 4 |
| 4. as 3, but only that fork unmasks SIGINT | 1 | `[readings-differ]`, the later test is unreached, and purba exits 4 | `[readings-differ]`, the later test passes, and purba exits 4 |
| 5. a test sends SIGTERM to a child that C code forked | 4 | the test is `interrupted`, and purba dies by SIGTERM | the test has a project error of its own, and purba exits 4 |

In 1, purba reads the interrupted case first, and takes its interrupt as its own ([`zygote.rs` L383](https://github.com/kalonji-tools/purba/blob/0d82d108a22aa3b5f07f1b94793ed95e6e98023d/crates/execution/src/zygote.rs#L383), [`interrupt.rs` L376-L393](https://github.com/kalonji-tools/purba/blob/0d82d108a22aa3b5f07f1b94793ed95e6e98023d/crates/execution/src/interrupt.rs#L376-L393) at `0d82d108`). So the next Ctrl-C is its second. In 2, purba still waits for the test that ignores SIGINT, because it reads the cases in the order of the tests ([`hand.rs` L232-L243](https://github.com/kalonji-tools/purba/blob/0d82d108a22aa3b5f07f1b94793ed95e6e98023d/crates/execution/src/hand.rs#L232-L243)).

### The commands

`python -I h.py <purba> <folder> <seconds of each Ctrl-C>` ran 1 and 2 with `2 4`, and 5 with `8`. `python -I lone.py <purba> <folder> one 1` ran 3 and 4, with `none` in place of `one` on `main`. Each folder holds `test_x.py` and a `pyproject.toml` with an empty `[tool.purba]`.

<details><summary><code>h.py</code></summary>

```python
import os, signal, subprocess, sys, time
purba, folder, times = sys.argv[1], sys.argv[2], [float(t) for t in sys.argv[3:]]
env = dict(os.environ, PURBA_PROTO_GROUP="one", PURBA_PROTO_CASES="4", PURBA_PROTO_LIMIT_MS="60000", PURBA_PROTO_DEATH="guard", PYTHONDONTWRITEBYTECODE="1")
child = subprocess.Popen([purba, "test_x.py"], cwd=folder, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True, preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
start = time.monotonic()
for at in times:
    try:
        child.wait(max(0, at - (time.monotonic() - start)))
        break
    except subprocess.TimeoutExpired:
        os.killpg(child.pid, signal.SIGINT)
        print(f"Ctrl-C to the group at {time.monotonic()-start:.2f} s")
out = child.communicate()[0].decode()
print(f"ended {child.returncode} at {time.monotonic()-start:.2f} s"); print(out)
```

</details>

<details><summary><code>lone.py</code></summary>

```python
import os, signal, subprocess, sys, time
purba, folder, group, cases = sys.argv[1:]
for name in ("marker", "two"):
    if os.path.exists(f"{folder}/{name}"): os.unlink(f"{folder}/{name}")
env = dict(os.environ, PURBA_PROTO_CASES=cases, PURBA_PROTO_LIMIT_MS="60000", PURBA_PROTO_DEATH="guard", PYTHONDONTWRITEBYTECODE="1")
if group == "one": env["PURBA_PROTO_GROUP"] = "one"
def start():
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})
child = subprocess.Popen([purba, "test_x.py"], cwd=folder, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True, preexec_fn=start)
t = time.monotonic()
while not os.path.exists(f"{folder}/marker") and time.monotonic() - t < 10: time.sleep(0.01)
time.sleep(0.5)
target = int(open(f"{folder}/marker").read())
os.kill(target, signal.SIGINT)
out = child.communicate(timeout=30)[0].decode()
print(f"SIGINT to the fork's pid alone; purba ended {child.returncode}; test_two ran: {os.path.exists(folder + '/two')}"); print(out)
```

</details>

### The tests and the output

<details><summary>1: <code>test_x.py</code></summary>

```python
import os
import signal
import time


def test_self() -> None:
    time.sleep(0.5)
    os.kill(os.getpid(), signal.SIGINT)
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_held() -> None:
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    time.sleep(6)
    got = 1
    assert got == 1
```

</details>

1, prototype:

```text
Ctrl-C to the group at 2.00 s
ended -2 at 2.00 s
purba: interrupt: SIGINT; a second interrupt exits at once
test_x.py::test_self interrupted

```

<details><summary>2: <code>test_x.py</code></summary>

```python
import os
import signal
import time


def test_held() -> None:
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    time.sleep(6)
    got = 1
    assert got == 1


def test_self() -> None:
    time.sleep(0.5)
    os.kill(os.getpid(), signal.SIGINT)
    time.sleep(0.1)
    got = 1
    assert got == 1
```

</details>

2, prototype:

```text
Ctrl-C to the group at 2.00 s
Ctrl-C to the group at 4.00 s
ended -2 at 4.00 s
purba: interrupt: SIGINT; a second interrupt exits at once

```

<details><summary>3: <code>test_x.py</code></summary>

```python
import os, signal, time
from pathlib import Path
TEST = []
def slow():
    if os.getpid() != TEST[0]:
        Path("marker").write_text(str(os.getpid()))
        time.sleep(3)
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

</details>

3, prototype:

```text
SIGINT to the fork's pid alone; purba ended -2; test_two ran: False
purba: interrupt: SIGINT; a second interrupt exits at once
test_x.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached

```

3, `main`:

```text
SIGINT to the fork's pid alone; purba ended 4; test_two ran: True
test_x.py::test_one project error: [readings-differ] assert slow() is True holds after the expectations before it, and raises when read alone
test_x.py::test_two passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q

```

<details><summary>4: <code>test_x.py</code></summary>

```python
import os, signal, time
from pathlib import Path
TEST = []
def slow():
    if os.getpid() != TEST[0]:
        signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})
        Path("marker").write_text(str(os.getpid()))
        time.sleep(3)
    return True
def test_one():
    TEST.append(os.getpid())
    assert 1 == 1
    assert slow() is True
def test_two():
    Path("two").touch()
    assert 2 == 2
```

</details>

4, prototype:

```text
SIGINT to the fork's pid alone; purba ended 4; test_two ran: False
test_x.py::test_one project error: [readings-differ] assert slow() is True holds after the expectations before it, and raises when read alone
2 cases: 1 blocked, 1 unreached; 1 project error
rerun 1 blocked: purba @.purba/failed.q

```

4, `main`:

```text
SIGINT to the fork's pid alone; purba ended 4; test_two ran: True
test_x.py::test_one project error: [readings-differ] assert slow() is True holds after the expectations before it, and raises when read alone
test_x.py::test_two passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q

```

<details><summary>5: <code>test_x.py</code></summary>

```python
import ctypes, os, signal, time
def test_one() -> None:
    libc = ctypes.PyDLL(None)
    pid = libc.fork()
    if pid == 0:
        libc.sleep(3)
        libc._exit(0)
    time.sleep(0.3)
    os.kill(pid, signal.SIGTERM)
    os.waitpid(pid, 0)
    got = 1
    assert got == 1
def test_two() -> None:
    got = 1
    assert got == 1
```

</details>

5, prototype:

```text
ended -15 at 0.41 s
purba: interrupt: SIGTERM; a second interrupt exits at once
test_x.py::test_one interrupted
    ⚠ line 7 reads the private name _exit
test_x.py::test_two passed
2 cases: 1 passed, 1 interrupted

```

5, `main`:

```text
ended 4 at 0.41 s
test_x.py::test_one project error: [second-path] line 5 went one way only, and the lines before the first expectation take one path; [second-path] line 6 did not run, and the lines before the first expectation take one path; [second-path] line 7 did not run, and the lines before the first expectation take one path
    ⚠ line 7 reads the private name _exit
test_x.py::test_two passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q

```

