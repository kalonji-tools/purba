## Probe: an open file that a later expectation reads, on `main` at `479c8f5d`

The wheel of `main` at `479c8f5d`, built with `maturin build`, on CPython 3.12.14 on Linux. Each script and each output is below.

**At its first expectation, the test's process forks a reader for each later expectation, before any reading** ([`load.rs` L748-L795](https://github.com/kalonji-tools/purba/blob/479c8f5d/crates/assertion/src/load.rs#L748-L795)). A fork shares the offset of an open file, and the buffer of a pipe or a socket, with the process that forked it. So the reader moves what the reading in order then reads.

| the test | forked, as `main` does | replayed |
|---|---|---|
| a file, two expectations read one line each | `failed`, each reading `''` | `[readings-differ] … holds after the expectations before it, and not when read alone` |
| the same, in a `with` | `failed`, each reading `''` | not run |
| a file, a line, then the rest | `failed`, each reading `''` | not run |
| a file, only the second expectation reads it | `[readings-differ] … holds when read alone, and not after the expectations before it` | `passed` |
| a file, only the first expectation reads it | `passed` | not run |
| each expectation opens its own file | `passed` | not run |
| a pipe through the ints of `os.pipe`, two reads | the run waits until `timeout 20` sends `SIGTERM`, then `interrupted` | `[readings-differ]` |
| a socket of `socketpair`, two `recv`, a timeout of 2 s | `raised: TimeoutError: timed out` | `[readings-differ]` |
| a `StringIO`, two reads | `[readings-differ]` | not run |
| an `mmap` of no file, two reads | `[readings-differ]` | not run |

A fork copies a `StringIO` and the place of an `mmap`, so their rows are right on `main`.

**A file that the module opens as it loads reaches each test.** The first test reads `'a\n'` and passes, and the second, the same check, reads `''` and fails.

**A replay costs about 8 ms for each later expectation, and its act again: 61 ms with an act of 50 ms.** A reader alone costs about 1 ms. A daemon thread forces each replay. These are medians of five rounds, ten cases a module:

| expectations | act | forked, ms a case | replayed, ms a case |
|---|---|---|---|
| 2 | 0 ms | 13.6 | 22.0 |
| 5 | 0 ms | 16.4 | 49.1 |
| 10 | 0 ms | 21.9 | 95.9 |
| 2 | 50 ms | 67.7 | 128.8 |
| 5 | 50 ms | 74.0 | 318.7 |
| 10 | 50 ms | 79.1 | 634.6 |

**Under pytest, 33 of loguru's 1,692 tests and 15 of click's 2,651 hold a new descriptor at their first assert, and have two or more asserts.** toolz has none of 193. The count leaves out each test that takes `capfd`, which purba has no twin of, and each test with a thread alive there, which `main` replays today. The added time is a model: each assert after the first costs 8.2 ms and the test's own time again.

| suite | tests | would replay | suite | added |
|---|---|---|---|---|
| loguru `28349be3` | 1,692 | 33 | 71.5 s | 35.5 s, of which 30.2 s are 2 tests of 5 s each, with 3 later asserts |
| click `e38188e9` | 2,651 | 15 | 3.3 s | 0.2 s |
| toolz `451af60d` | 193 | 0 | 0.2 s | 0 |

The plugin reads the descriptors other than 0, 1 and 2 before the setup of each test, and again at the line of its first `assert`, while its frame lives. A pytest test can open a file after its first assert, and a port to purba moves each check to the end. So each count is a floor.

### 1. A fork reads a later expectation alone

<details><summary><code>test_open.py</code></summary>

```python
import io
import mmap
import socket

DATA = "/tmp/claude-probe-open-file-894c2b/probe/data.txt"  # holds "a\nb\n"


# P1: a file, two checks read one line each; a right test
def test_file_two_lines():
    f = open(DATA)
    assert f.readline() == "a\n"
    assert f.readline() == "b\n"


# P2: a file, one check reads it whole
def test_file_one_check():
    f = open(DATA)
    assert f.read() == "a\nb\n"


# P3: a file, the second check reads no content
def test_file_then_mode():
    f = open(DATA)
    assert f.read() == "a\nb\n"
    assert f.mode == "r"


# P4: a file, a line, then the rest
def test_file_line_then_rest():
    f = open(DATA)
    assert f.readline() == "a\n"
    assert f.read() == "b\n"


# P5: P1 inside a with
def test_file_in_with():
    with open(DATA) as f:
        assert f.readline() == "a\n"
        assert f.readline() == "b\n"


# P6: each check opens its own file
def test_file_each_check_opens():
    assert open(DATA).readline() == "a\n"
    assert open(DATA).read() == "a\nb\n"


# P7: a StringIO, two checks read one line each
def test_stringio_two_lines():
    s = io.StringIO("a\nb\n")
    assert s.readline() == "a\n"
    assert s.readline() == "b\n"


# P8: a socket, two checks receive one byte each; a timeout stops a hang
def test_socket_two_recv():
    a, b = socket.socketpair()
    a.sendall(b"xy")
    b.settimeout(2)
    assert b.recv(1) == b"x"
    assert b.recv(1) == b"y"


# P9: an anonymous mmap, two checks read one byte each
def test_mmap_two_reads():
    m = mmap.mmap(-1, 2)
    m.write(b"ab")
    m.seek(0)
    assert m.read(1) == b"a"
    assert m.read(1) == b"b"
```

</details>

<details><summary><code>test_one_later.py</code></summary>

```python
DATA = "/tmp/claude-probe-open-file-894c2b/probe/data.txt"  # holds "a\nb\n"


# P11: one check reads the file, and it is not the first check
def test_file_read_by_second_check_only():
    f = open(DATA)
    n = 2
    assert n == 2
    assert f.read() == "a\nb\n"


# P12: one check reads the file, and it is the first check
def test_file_read_by_first_check_only():
    f = open(DATA)
    n = 2
    assert f.read() == "a\nb\n"
    assert n == 2
```

</details>

<details><summary><code>hang/test_pipe.py</code></summary>

```python
import os


# P10: a pipe, read through int descriptors; two checks read one byte each
def test_pipe_two_reads():
    r, w = os.pipe()
    os.write(w, b"xy")
    assert os.read(r, 1) == b"x"
    assert os.read(r, 1) == b"y"
```

</details>

<details><summary><code>run.sh</code></summary>

```bash
#!/usr/bin/env bash
# Runs the open-file probe on the wheel of this clone (main 479c8f5d).
set -u
D=/tmp/claude-probe-open-file-894c2b
cd "$D/probe"
printf 'a\nb\n' > data.txt
printf '[tool.purba]\n' > pyproject.toml
printf '[tool.purba]\n' > hang/pyproject.toml
if [ ! -x "$D/venv/bin/purba" ]; then
  mise exec -C "$D" -- python -m venv "$D/venv"
  "$D/venv/bin/pip" install -q "$D"/target/wheels/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
fi
echo "== git: $(git -C "$D" rev-parse --short HEAD)  python: $("$D/venv/bin/python" -c 'import sys; print(sys.version.split()[0], sys.abiflags or "-")')"
echo "== purba test_open.py"
"$D/venv/bin/purba" test_open.py; echo "exit $?"
echo "== purba hang/test_pipe.py (timeout 20 s)"
(cd hang && timeout 20 "$D/venv/bin/purba" test_pipe.py); echo "exit $?"
```

</details>

<details><summary>output of <code>run.sh</code></summary>

```text
== git: 479c8f5d  python: 3.12.14 -
== purba test_open.py
test_open.py::test_file_two_lines failed
    assert f.readline() == "a\n"
      expected  'a\n'
      reading   ''
    assert f.readline() == "b\n"
      expected  'b\n'
      reading   ''
test_open.py::test_file_one_check passed
test_open.py::test_file_then_mode passed
test_open.py::test_file_line_then_rest failed
    assert f.readline() == "a\n"
      expected  'a\n'
      reading   ''
    assert f.read() == "b\n"
      expected  'b\n'
      reading   ''
test_open.py::test_file_in_with failed
    assert f.readline() == "a\n"
      expected  'a\n'
      reading   ''
    assert f.readline() == "b\n"
      expected  'b\n'
      reading   ''
test_open.py::test_file_each_check_opens passed
test_open.py::test_stringio_two_lines project error: [readings-differ] assert s.readline() == "b\n" holds after the expectations before it, and not when read alone
test_open.py::test_socket_two_recv raised: TimeoutError: timed out
test_open.py::test_mmap_two_reads project error: [readings-differ] assert m.read(1) == b"b" holds after the expectations before it, and not when read alone
9 cases: 3 passed, 3 failed, 1 raised, 2 blocked; 2 project errors
rerun 3 failed, 1 raised, 2 blocked: purba @.purba/failed.q
exit 1
== purba hang/test_pipe.py (timeout 20 s)
purba: interrupt: SIGTERM; a second interrupt exits at once
test_pipe.py::test_pipe_two_reads interrupted
1 case: 1 interrupted
exit 124
```

</details>

<details><summary>output of <code>purba test_one_later.py</code></summary>

```text
test_one_later.py::test_file_read_by_second_check_only project error: [readings-differ] assert f.read() == "a\nb\n" holds when read alone, and not after the expectations before it
test_one_later.py::test_file_read_by_first_check_only passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit 4
```

</details>

### 2. A replay reads a later expectation alone

main has no trigger for a descriptor, so a daemon thread that is alive at the first expectation forces each replay.

<details><summary><code>replay/test_replay.py</code></summary>

```python
import os
import socket
import threading
import time

DATA = "/tmp/claude-probe-open-file-894c2b/probe/data.txt"  # holds "a\nb\n"


def alive():
    """A thread alive at the first check makes main replay each later check, not fork it."""
    t = threading.Thread(target=time.sleep, args=(0.3,), daemon=True)
    t.start()
    return t


# R1: P1 under a replay; a file, two checks read one line each
def test_replay_file_two_lines():
    t = alive()
    f = open(DATA)
    assert f.readline() == "a\n"
    assert f.readline() == "b\n"


# R2: P11 under a replay; one check reads the file, and it is not the first
def test_replay_file_second_check_only():
    t = alive()
    f = open(DATA)
    n = 2
    assert n == 2
    assert f.read() == "a\nb\n"


# R3: a pipe through int fds under a replay
def test_replay_pipe_two_reads():
    t = alive()
    r, w = os.pipe()
    os.write(w, b"xy")
    assert os.read(r, 1) == b"x"
    assert os.read(r, 1) == b"y"


# R4: a socket under a replay
def test_replay_socket_two_recv():
    t = alive()
    a, b = socket.socketpair()
    a.sendall(b"xy")
    b.settimeout(2)
    assert b.recv(1) == b"x"
    assert b.recv(1) == b"y"


# R5: a replay with no file; control
def test_replay_control():
    t = alive()
    n = 2
    assert n == 2
    assert t.daemon is True
```

</details>

<details><summary>output of <code>purba test_replay.py</code></summary>

```text
test_replay.py::test_replay_file_two_lines project error: [readings-differ] assert f.readline() == "b\n" holds after the expectations before it, and not when read alone
test_replay.py::test_replay_file_second_check_only passed
test_replay.py::test_replay_pipe_two_reads project error: [readings-differ] assert os.read(r, 1) == b"y" holds after the expectations before it, and not when read alone
test_replay.py::test_replay_socket_two_recv project error: [readings-differ] assert b.recv(1) == b"y" holds after the expectations before it, and not when read alone
test_replay.py::test_replay_control passed
5 cases: 2 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q
exit 4
```

</details>

### 3. A file that the module opens as it loads

<details><summary><code>module/test_module_file.py</code></summary>

```python
F = open("/tmp/claude-probe-open-file-894c2b/probe/data.txt")  # holds "a\nb\n"; opened at load


# M1 and M2: each test reads the first line of the module's file; each alone is right
def test_first_reads_a():
    assert F.readline() == "a\n"


def test_second_reads_a():
    assert F.readline() == "a\n"
```

</details>

<details><summary>output of <code>purba test_module_file.py</code></summary>

```text
test_module_file.py::test_first_reads_a passed
test_module_file.py::test_second_reads_a failed
    assert F.readline() == "a\n"
      expected  'a\n'
      reading   ''
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q
exit 1
```

</details>

### 4. The time of a fork and of a replay

<details><summary><code>bench.py</code></summary>

```python
"""Time main's fork against main's replay, per case.

A replay is forced by a daemon thread that is alive at the first check (main replays then);
the fork variant starts and joins the same kind of thread, so both pay for one thread.
Each module holds CASES tests of one shape. Each round runs every module once, in a shuffled
order; the report gives the median wall time per case over ROUNDS rounds.
Run: /tmp/claude-probe-open-file-894c2b/venv/bin/python -I bench.py
"""

import os
import random
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
PURBA = HERE.parent / "venv" / "bin" / "purba"
CASES = 10
ROUNDS = 5
CHECKS = (2, 5, 10)
ACT_MS = (0, 50)
VARIANTS = ("fork", "replay")

HEAD = '''import threading
import time

EVER = threading.Event()
'''

TEST = '''

def test_{i}():
{thread}
{act}{binds}
{checks}
'''


def module(variant: str, checks: int, act_ms: int) -> str:
    if variant == "replay":
        thread = "    t = threading.Thread(target=EVER.wait, daemon=True)\n    t.start()"
    else:
        thread = "    t = threading.Thread(target=int)\n    t.start()\n    t.join()"
    act = f"    time.sleep({act_ms / 1000})\n" if act_ms else ""
    binds = "\n".join(f"    v{j} = {j}" for j in range(checks))
    lines = "\n".join(f"    assert v{j} == {j}" for j in range(checks))
    body = "".join(
        TEST.format(i=i, thread=thread, act=act, binds=binds, checks=lines) for i in range(CASES)
    )
    return HEAD + body


def main() -> None:
    work = HERE / "mods"
    work.mkdir(exist_ok=True)
    (work / "pyproject.toml").write_text("[tool.purba]\n")
    shapes = [(v, k, a) for v in VARIANTS for k in CHECKS for a in ACT_MS]
    for v, k, a in shapes:
        (work / f"test_{v}_k{k}_a{a}.py").write_text(module(v, k, a))
    times: dict[tuple[str, int, int], list[float]] = {s: [] for s in shapes}
    rng = random.Random(1601)
    for r in range(ROUNDS):
        order = shapes[:]
        rng.shuffle(order)
        for v, k, a in order:
            name = f"test_{v}_k{k}_a{a}.py"
            start = time.perf_counter()
            done = subprocess.run([str(PURBA), name], cwd=work, capture_output=True, text=True)
            took = time.perf_counter() - start
            last = done.stdout.strip().splitlines()[-1] if done.stdout.strip() else done.stderr
            if done.returncode != 0 or f"{CASES} passed" not in last:
                sys.exit(f"{name}: exit {done.returncode}: {last}\n{done.stdout}{done.stderr}")
            times[(v, k, a)].append(took * 1000 / CASES)
        print(f"round {r + 1} done", file=sys.stderr)
    print(f"python {sys.version.split()[0]}  cpus {os.cpu_count()}  cases/module {CASES}  rounds {ROUNDS}")
    print("checks  act_ms   fork ms/case   replay ms/case   replay-fork   per later check")
    for k in CHECKS:
        for a in ACT_MS:
            f = statistics.median(times[("fork", k, a)])
            p = statistics.median(times[("replay", k, a)])
            print(f"{k:>6}  {a:>6}   {f:>12.1f}   {p:>14.1f}   {p - f:>11.1f}   {(p - f) / (k - 1):>15.1f}")
    print("raw ms/case per round:")
    for s in shapes:
        print(" ", s, " ".join(f"{t:.1f}" for t in times[s]))


if __name__ == "__main__":
    main()
```

</details>

<details><summary>output of <code>bench.py</code>, then of a <code>timeit</code> of <code>os.listdir("/proc/self/fd")</code></summary>

```text
round 1 done
round 2 done
round 3 done
round 4 done
round 5 done
python 3.12.14  cpus 22  cases/module 10  rounds 5
checks  act_ms   fork ms/case   replay ms/case   replay-fork   per later check
     2       0           13.6             22.0           8.5               8.5
     2      50           67.7            128.8          61.1              61.1
     5       0           16.4             49.1          32.7               8.2
     5      50           74.0            318.7         244.7              61.2
    10       0           21.9             95.9          74.0               8.2
    10      50           79.1            634.6         555.5              61.7
raw ms/case per round:
  ('fork', 2, 0) 13.6 13.9 12.8 13.6 12.9
  ('fork', 2, 50) 67.9 68.3 67.4 67.2 67.7
  ('fork', 5, 0) 16.4 16.6 15.1 16.3 17.0
  ('fork', 5, 50) 74.3 73.9 74.0 74.5 72.7
  ('fork', 10, 0) 21.7 22.5 21.5 22.3 21.9
  ('fork', 10, 50) 79.1 78.5 79.9 79.1 78.2
  ('replay', 2, 0) 22.0 21.1 21.3 22.8 22.9
  ('replay', 2, 50) 129.1 128.8 128.9 127.9 128.8
  ('replay', 5, 0) 49.1 52.3 46.4 49.3 48.8
  ('replay', 5, 50) 317.8 318.7 320.5 316.4 320.3
  ('replay', 10, 0) 95.6 95.9 97.3 96.3 94.0
  ('replay', 10, 50) 635.8 639.9 634.6 634.3 633.6
listdir /proc/self/fd: 1.8 us per call, 4 fds
```

</details>

### 5. How many tests of three suites would replay

<details><summary><code>fdprobe.py</code>, the pytest plugin</summary>

```python
"""pytest plugin: which tests leave a file descriptor open at their first assert.

Baseline: the fd table before the test's setup, so a fixture's open file counts, as purba's
zygote baseline would count it. Point of measure: the first line of the test function's source
that holds an `assert`, reached with the test's frame alive (sys.settrace on that code object
alone). A test whose first assert never runs is counted as `unreached`.
Writes one JSON line per test to $FD_PROBE_OUT.
"""

from __future__ import annotations

import ast
import inspect
import json
import os
import sys
import textwrap
import threading
import time

import pytest

OUT = open(os.environ["FD_PROBE_OUT"], "a", buffering=1)  # noqa: SIM115
OWN = OUT.fileno()


def fds() -> dict[int, str]:
    table = {}
    for name in os.listdir("/proc/self/fd"):
        fd = int(name)
        if fd == OWN or fd <= 2:  # purba captures stdio its own way; pytest swaps fds 1 and 2
            continue
        try:
            table[fd] = os.readlink(f"/proc/self/fd/{name}")
        except OSError:
            pass  # the fd of the listing itself, closed by now
    return table


def asserts_of(func) -> tuple[int | None, int]:
    """The absolute line of the first `assert` in the function's source, and how many it holds."""
    try:
        lines, start = inspect.getsourcelines(func)
        tree = ast.parse(textwrap.dedent("".join(lines)))
    except (OSError, TypeError, SyntaxError):
        return None, 0
    found = sorted(n.lineno for n in ast.walk(tree) if isinstance(n, ast.Assert))
    if not found:
        return None, 0
    return start + found[0] - 1, len(found)


def kind(target: str) -> str:
    for prefix in ("socket:", "pipe:", "anon_inode:"):
        if target.startswith(prefix):
            return prefix[:-1]
    if target.startswith("/dev/"):
        return "dev"
    return "file"


@pytest.hookimpl(hookwrapper=True)
def pytest_runtest_protocol(item, nextitem):
    func = getattr(item, "function", None)
    func = inspect.unwrap(func) if func is not None else None
    line, count = asserts_of(func) if func is not None else (None, 0)
    code = getattr(func, "__code__", None)
    seen: dict[str, dict[int, str]] = {}
    before = fds()

    def local(frame, event, arg):
        if event == "line" and frame.f_lineno == line and "at" not in seen:
            seen["at"] = fds()
            seen["threads"] = {threading.active_count(): ""}  # main already replays when > 1
        return local

    def outer(frame, event, arg):
        return local if frame.f_code is code else None

    timing: dict[str, float] = {}
    old = sys.gettrace()
    if line is not None and code is not None:
        sys.settrace(outer)
    timing["start"] = time.perf_counter()
    try:
        yield
    finally:
        sys.settrace(old)
        timing["took"] = time.perf_counter() - timing["start"]
    at = seen.get("at")
    new = (
        sorted({kind(t) + " " + t for fd, t in at.items() if before.get(fd) != t and not t.startswith("/proc/")})
        if at is not None
        else None
    )
    OUT.write(
        json.dumps(
            {
                "id": item.nodeid,
                "asserts": count,
                "reached": at is not None,
                "threads": next(iter(seen["threads"])) if "threads" in seen else None,
                "fixtures": sorted(getattr(item, "fixturenames", ())),
                "new": new,
                "ms": round(timing["took"] * 1000, 2),
            }
        )
        + "\n"
    )
```

</details>

<details><summary><code>run.sh</code></summary>

```bash
#!/usr/bin/env bash
# Runs loguru, click and toolz (the corpus clones at their pinned commits) under pytest with the
# fdprobe plugin, and writes one JSON line per test to out-<suite>.jsonl.
set -u
F=/tmp/claude-probe-open-file-894c2b/freq
C=/tmp/claude-corpus-open-file-894c2b
if [ ! -x "$F/venv/bin/pytest" ]; then
  /tmp/claude-probe-open-file-894c2b/venv/bin/python -m venv "$F/venv"
  "$F/venv/bin/pip" install -q pytest==9.1.1 colorama==0.4.6 freezegun==1.5.0
fi
# click's tests read its package metadata
"$F/venv/bin/python" -c 'import importlib.metadata as m; m.version("click")' 2>/dev/null ||
  "$F/venv/bin/pip" install -q --no-deps "$C/click"
"$F/venv/bin/python" -c 'import sys, pytest; print("python", sys.version.split()[0], "pytest", pytest.__version__)'
run() {  # suite, PYTHONPATH addition, extra pytest args
  local suite=$1 path=$2
  shift 2
  rm -f "$F/out-$suite.jsonl"
  echo "== $suite $(git -C "$C/$suite" rev-parse --short HEAD)"
  (cd "$C/$suite" && FD_PROBE_OUT="$F/out-$suite.jsonl" PYTHONPATH="$F:$path" \
    timeout 900 "$F/venv/bin/python" -m pytest -p fdprobe -p no:cacheprovider -q -s --no-header \
    -o addopts="" "$@" 2>&1 | tail -4)
}
run loguru "$C/loguru" tests --ignore=tests/typesafety
run click "$C/click/src" tests -m "not stress"
run toolz "$C/toolz" toolz
```

</details>

<details><summary><code>tally.py</code></summary>

```python
"""Tally out-<suite>.jsonl: how many tests a trigger "the act left an fd open" would replay.

A test "pays" when its first assert sees an fd (beyond 0-2) that was not open before its setup,
and its source holds 2 or more asserts. Of those:
  capfd   - it takes pytest's capfd/capfdbinary, whose temp files purba has no twin of: dropped
  threads - a thread other than the main one is alive at its first assert: main replays it today
  new     - the rest: the trigger adds its replays
The added time of a "new" test is estimated as (asserts - 1) x (its own time + 8.2 ms), from the
bench: each later check under replay costs about 8.2 ms plus the whole test again.
Run: venv/bin/python -I tally.py
"""

import collections
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPLAY_MS = 8.2
CAPFD = {"capfd", "capfdbinary"}


def cost(r: dict) -> float:
    return (r["asserts"] - 1) * (r["ms"] + REPLAY_MS)


print("suite    tests reached fd-open pays | capfd threads  new | suite s  +new s    +%  median +ms/new")
for suite in ("loguru", "click", "toolz"):
    rows = [json.loads(line) for line in (HERE / f"out-{suite}.jsonl").read_text().splitlines()]
    reached = [r for r in rows if r["reached"]]
    opened = [r for r in reached if r["new"]]
    pays = [r for r in opened if r["asserts"] >= 2]
    capfd = [r for r in pays if CAPFD & set(r["fixtures"])]
    threads = [r for r in pays if r not in capfd and (r["threads"] or 1) > 1]
    new = [r for r in pays if r not in capfd and r not in threads]
    total = sum(r["ms"] for r in rows)
    extra = sum(cost(r) for r in new)
    costs = sorted(cost(r) for r in new)
    median = costs[len(costs) // 2] if costs else 0.0
    print(
        f"{suite:<7} {len(rows):>6} {len(reached):>7} {len(opened):>7} {len(pays):>4} | "
        f"{len(capfd):>5} {len(threads):>7} {len(new):>4} | {total / 1000:>7.1f} {extra / 1000:>6.1f} "
        f"{100 * extra / total:>5.1f}% {median:>8.1f}"
    )
    kinds = collections.Counter(t.split(" ", 1)[0] for r in new for t in r["new"])
    print(f"        fds in 'new': {dict(kinds)}")
    names = collections.Counter(
        t.split(" ", 1)[1].rsplit("/", 1)[-1] if t.startswith("file ") else t.split(":")[0]
        for r in new
        for t in r["new"]
    )
    print(f"        commonest: {names.most_common(5)}")
    for r in sorted(new, key=cost, reverse=True)[:3]:
        print(f"        worst +{cost(r):.0f} ms: {r['id']}  asserts {r['asserts']}  {r['ms']} ms")
```

</details>

<details><summary>output of <code>tally.py</code></summary>

```text
suite    tests reached fd-open pays | capfd threads  new | suite s  +new s    +%  median +ms/new
loguru    1692    1091     120   67 |     0      34   33 |    71.5   35.5  49.7%     46.7
        fds in 'new': {'file': 29, 'anon_inode': 2, 'socket': 8, 'dev': 1, 'pipe': 12}
        commonest: [('test.log', 13), ('pipe pipe', 12), ('socket socket', 8), ('file.log', 6), ('anon_inode anon_inode', 2)]
        worst +15086 ms: tests/test_filesink_rotation.py::test_time_rotation_reopening_native[True]  asserts 4  5020.44 ms
        worst +15082 ms: tests/test_filesink_rotation.py::test_time_rotation_reopening_native[False]  asserts 4  5019.05 ms
        worst +1023 ms: tests/test_multiprocessing.py::test_no_deadlock_if_internal_lock_in_use[True-False]  asserts 2  1014.87 ms
click     2651    2362     101   85 |    70       0   15 |     3.3    0.2   7.4%      9.7
        fds in 'new': {'file': 17, 'pipe': 2}
        commonest: [('#3695446 (deleted)', 2), ('#3695447 (deleted)', 2), ('pipe pipe', 2), ('tmpe81q_akv', 1), ('tmpp_mscnm9', 1)]
        worst +57 ms: tests/test_testing.py::test_capture_pytest_matrix[capfd-fd]  asserts 7  1.36 ms
        worst +57 ms: tests/test_testing.py::test_capture_pytest_matrix[capfd-sys]  asserts 7  1.24 ms
        worst +12 ms: tests/test_termui.py::test_edit  asserts 2  3.3 ms
toolz      193     183       0    0 |     0       0    0 |     0.2    0.0   0.0%      0.0
        fds in 'new': {}
        commonest: []
```

</details>

### 6. A pipe whose read end does not block, and a file that a fixture opens

The spec tests these two rows. The second script forces a replay with a daemon thread.

<details><summary><code>spec/test_spec_rows.py</code></summary>

```python
import os
from typing import TextIO

from purba import use

DATA = "/tmp/claude-probe-open-file-894c2b/probe/data.txt"  # holds "a\nb\n"


def opened() -> TextIO:
    return open(DATA)


# T5: a pipe of os.pipe, its read end not blocking
def test_pipe_not_blocking():
    r, w = os.pipe()
    os.write(w, b"xy")
    os.set_blocking(r, False)
    assert os.read(r, 1) == b"x"
    assert os.read(r, 1) == b"y"


# T7: a file that a fixture opens for an input
def test_fixture_file(f: TextIO = use(opened)):
    assert f.readline() == "a\n"
    assert f.readline() == "b\n"
```

</details>

<details><summary>output of <code>purba test_spec_rows.py</code></summary>

```text
test_spec_rows.py::test_pipe_not_blocking raised: BlockingIOError: [Errno 11] Resource temporarily unavailable
test_spec_rows.py::test_fixture_file failed
    assert f.readline() == "a\n"
      expected  'a\n'
      reading   ''
    assert f.readline() == "b\n"
      expected  'b\n'
      reading   ''
2 cases: 1 failed, 1 raised
rerun 1 failed, 1 raised: purba @.purba/failed.q
exit 1
```

</details>

<details><summary><code>spec/test_fixture_replay.py</code></summary>

```python
import threading
import time
from typing import TextIO

from purba import use

DATA = "/tmp/claude-probe-open-file-894c2b/probe/data.txt"  # holds "a\nb\n"


def opened() -> TextIO:
    return open(DATA)


# T7 under a replay, forced by a daemon thread alive at the first expectation
def test_fixture_file_replayed(f: TextIO = use(opened)):
    t = threading.Thread(target=time.sleep, args=(0.3,), daemon=True)
    t.start()
    assert f.readline() == "a\n"
    assert f.readline() == "b\n"
```

</details>

<details><summary>output of <code>purba test_fixture_replay.py</code></summary>

```text
test_fixture_replay.py::test_fixture_file_replayed project error: [readings-differ] assert f.readline() == "b\n" holds after the expectations before it, and not when read alone
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit 4
```

</details>

Assisted-by: Claude:claude-opus-5-5
