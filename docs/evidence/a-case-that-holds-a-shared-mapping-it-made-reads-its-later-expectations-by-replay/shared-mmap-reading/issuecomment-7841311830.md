## Probe: the routes of round 1, on the wheel of `42b56789`

A fresh wheel of `main` at `42b56789`, CPython 3.12.14, Linux. Each run gives the same lines, three runs for each file. A file written by its name breaks as the anonymous `mmap` does: a reading that the fork makes alone lands first.

| the test | read alone by a fork (`main`) | read alone by a replay (a live thread forces it) | the right outcome |
|---|---|---|---|
| M2: an anonymous shared `mmap`, both expectations write | `failed`, readings 1 and 2 | `[readings-differ] … holds after the expectations before it, and not when read alone` | `readings-differ` |
| M5: an anonymous shared `mmap`, only the second writes | `[readings-differ] … holds when read alone, and not after the expectations before it` | `passed` | `passed` |
| M6: a private `mmap`, both write | `[readings-differ] … holds after …` | the same | `readings-differ` |
| S1: `shared_memory`, both write | `[readings-differ] … holds after …`: it holds a descriptor, so `main` replays it | the same | `readings-differ` |
| F1: a file in `tempfile`'s folder, written by its name, both write | `failed`, readings 2 and 3; the file reads `b a b` | `[readings-differ] … holds after …`; the file reads `a b b` | `readings-differ` |
| F2: F1, but only the second writes | `[readings-differ] … holds when read alone, and not after …` | `[readings-differ] … holds after …, and not when read alone` | `passed` |

- **A replay reads an anonymous `mmap` right.** A replay makes its own `mmap`, so its write does not reach the case.
- **A replay runs after the case's process ends** ([the record of a process of its own, L43](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L43)). So F1's replay reads after the case wrote `a b`, and gets the right outcome. F2's replay gets a false one.
- **F1 and F2 hold no descriptor at the first expectation.** Each call opens the file by its name and closes it. So [the descriptor rule, L36](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md?plain=1#L36) does not see them, and a list of mappings would not either.
- **`tempfile` gives `/tmp` on `main`.** [The record of a stock's undo, L119](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L119) decides a folder for each case, and execution has not built it. A folder for each case would not change F1 or F2: the case and its forks share it.
- **`/proc/self/maps` shows an anonymous shared `mmap` as a row `rw-s … /dev/zero (deleted)`**, a `shared_memory` as `rw-s … /dev/shm/psm_…`, and a private `mmap` as `rw-p` with no name. A process that loaded purba has 75 rows and no shared row. One read of the file takes 47.7 µs, the mean of 2,000 reads in Python.
- **On macOS, an anonymous `mmap` with `MAP_SHARED` gets the inheritance `VM_INHERIT_SHARE`** ([XNU `kern_mman.c` L808-L809 at `ac9718fb`](https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_mman.c#L808-L809)). No probe ran on macOS.

<details><summary>the probe: <code>test_shared.py</code>, <code>test_replay.py</code>, <code>maps.py</code>, the two scripts and their output</summary>

`test_shared.py`:

```python
import mmap
import os
import tempfile
from multiprocessing import shared_memory


def taker(m):
    """Each call gives the byte at 0, and adds one to it: a reading that writes."""

    def take():
        n = m[0]
        m[0] = n + 1
        return n

    return take


def lines(path):
    """The lines of the file at `path`, or 0 when it is missing."""
    if not os.path.exists(path):
        return 0
    with open(path) as f:
        return len(f.readlines())


def appender(path):
    """Each call adds a line to the file at `path`, by its name, and gives its lines."""

    def append(line):
        with open(path, "a") as f:
            f.write(line + "\n")
        return lines(path)

    return append


# M2: an anonymous shared mmap; both checks write (this issue's case)
def test_anonymous_both_write():
    take = taker(mmap.mmap(-1, 1))
    assert take() == 0
    assert take() == 1


# M5: an anonymous shared mmap; only the second check writes
def test_anonymous_second_writes():
    m = mmap.mmap(-1, 1)
    take = taker(m)
    assert m[0] == 0
    assert take() == 0


# M6: M2 with a private anonymous mmap, which a fork copies
def test_private_both_write():
    take = taker(mmap.mmap(-1, 1, flags=mmap.MAP_PRIVATE))
    assert take() == 0
    assert take() == 1


# S1: M2 with shared_memory, which holds a descriptor
def test_shared_memory_both_write():
    shm = shared_memory.SharedMemory(create=True, size=1)
    take = taker(shm.buf)
    assert take() == 0
    assert take() == 1


# F1: a file in TMPDIR written by its name; both checks write; no descriptor stays open
def test_file_by_name_both_write():
    append = appender(os.path.join(tempfile.gettempdir(), "f1.txt"))
    assert append("a") == 1
    assert append("b") == 2


# F2: F1, but only the second check writes
def test_file_by_name_second_writes():
    path = os.path.join(tempfile.gettempdir(), "f2.txt")
    append = appender(path)
    assert lines(path) == 0
    assert append("b") == 1
```

`test_replay.py` is `test_shared.py` with this function above it, and a call `hold()` as the first line of each test:

```python
import threading


def hold():
    """A live daemon thread at the first expectation: main then reads each later expectation by replay."""
    threading.Thread(target=threading.Event().wait, daemon=True).start()
```

`maps.py`:

```python
"""What /proc/self/maps shows of a shared mapping, and what one read of it costs, in a process that loaded purba."""

import mmap
import time

import purba  # noqa: F401  # loads the extension, as a test's process has it

from multiprocessing import shared_memory


def rows():
    with open("/proc/self/maps") as f:
        return f.read().splitlines()


def shared(rs):
    return [r for r in rs if r.split()[1][3] == "s"]


before = rows()
print(f"rows before: {len(before)}, shared before: {len(shared(before))}")
for r in shared(before):
    print("  before:", r)

anon = mmap.mmap(-1, 1)
private = mmap.mmap(-1, 1, flags=mmap.MAP_PRIVATE)
shm = shared_memory.SharedMemory(create=True, size=1)
after = rows()
new = [r for r in after if r not in before]
print(f"rows after: {len(after)}, new rows: {len(new)}")
for r in new:
    print("  new:", r)

n = 2000
t = time.perf_counter()
for _ in range(n):
    rows()
print(f"one read of /proc/self/maps: {(time.perf_counter() - t) / n * 1e6:.1f} us (median-free mean of {n})")
shm.close()
shm.unlink()
```

`run.sh`:

```bash
#!/usr/bin/env bash
# Runs the shared-state probe on the wheel of main 42b56789, three times, then the maps probe.
set -u
D=/tmp/claude-1621-894c2b
V="$D/venv-42b56789"
cd "$D/probe"
printf '[tool.purba]\n' > pyproject.toml
echo "== git: $(git -C "$D/clone" rev-parse --short HEAD)  python: $("$V/bin/python" -c 'import sys; print(sys.version.split()[0], sys.abiflags or "-")')  $(uname -sr)"
for i in 1 2 3; do
  # F1 and F2 write in tempfile's folder, which is /tmp on main: start each run without them.
  rm -f /tmp/f1.txt /tmp/f2.txt
  echo "== run $i: purba test_shared.py"
  timeout 60 "$V/bin/purba" test_shared.py; echo "exit $?"
  echo "== /tmp/f1.txt after run $i: $(tr '\n' ' ' < /tmp/f1.txt)"
done
rm -f /tmp/f1.txt /tmp/f2.txt
echo "== maps.py"
"$V/bin/python" maps.py
```

`run-replay.sh`:

```bash
#!/usr/bin/env bash
# Runs the probe's tests with a live thread, which makes main read later expectations by replay; three times.
set -u
D=/tmp/claude-1621-894c2b
V="$D/venv-42b56789"
cd "$D/probe"
echo "== git: $(git -C "$D/clone" rev-parse --short HEAD)  python: $("$V/bin/python" -c 'import sys; print(sys.version.split()[0], sys.abiflags or "-")')  $(uname -sr)"
for i in 1 2 3; do
  rm -f /tmp/f1.txt /tmp/f2.txt
  echo "== run $i: purba test_replay.py"
  timeout 120 "$V/bin/purba" test_replay.py; echo "exit $?"
  echo "== /tmp/f1.txt after run $i: $(tr '\n' ' ' < /tmp/f1.txt)"
done
rm -f /tmp/f1.txt /tmp/f2.txt
```

`run.sh`'s output. Each run also printed two lines of a `resource_tracker` warning, about the shared memory that S1 leaves; they are cut here.

```text
== git: 42b56789  python: 3.12.14 -  Linux 7.3.9
== run 1: purba test_shared.py
test_shared.py::test_anonymous_both_write failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_shared.py::test_anonymous_second_writes project error: [readings-differ] assert take() == 0 holds when read alone, and not after the expectations before it
test_shared.py::test_private_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_shared.py::test_shared_memory_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_shared.py::test_file_by_name_both_write failed
    assert append("a") == 1
      expected  1
      reading   2
    assert append("b") == 2
      expected  2
      reading   3
test_shared.py::test_file_by_name_second_writes project error: [readings-differ] assert append("b") == 1 holds when read alone, and not after the expectations before it
6 cases: 2 failed, 4 blocked; 4 project errors
rerun 2 failed, 4 blocked: purba @.purba/failed.q
exit 1
== /tmp/f1.txt after run 1: b a b 
== run 2: purba test_shared.py
test_shared.py::test_anonymous_both_write failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_shared.py::test_anonymous_second_writes project error: [readings-differ] assert take() == 0 holds when read alone, and not after the expectations before it
test_shared.py::test_private_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_shared.py::test_shared_memory_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_shared.py::test_file_by_name_both_write failed
    assert append("a") == 1
      expected  1
      reading   2
    assert append("b") == 2
      expected  2
      reading   3
test_shared.py::test_file_by_name_second_writes project error: [readings-differ] assert append("b") == 1 holds when read alone, and not after the expectations before it
6 cases: 2 failed, 4 blocked; 4 project errors
rerun 2 failed, 4 blocked: purba @.purba/failed.q
exit 1
== /tmp/f1.txt after run 2: b a b 
== run 3: purba test_shared.py
test_shared.py::test_anonymous_both_write failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_shared.py::test_anonymous_second_writes project error: [readings-differ] assert take() == 0 holds when read alone, and not after the expectations before it
test_shared.py::test_private_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_shared.py::test_shared_memory_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_shared.py::test_file_by_name_both_write failed
    assert append("a") == 1
      expected  1
      reading   2
    assert append("b") == 2
      expected  2
      reading   3
test_shared.py::test_file_by_name_second_writes project error: [readings-differ] assert append("b") == 1 holds when read alone, and not after the expectations before it
6 cases: 2 failed, 4 blocked; 4 project errors
rerun 2 failed, 4 blocked: purba @.purba/failed.q
exit 1
== /tmp/f1.txt after run 3: b a b 
== maps.py
rows before: 75, shared before: 0
rows after: 78, new rows: 3
  new: 77c99c526000-77c99c527000 rw-s 00000000 00:25 56871                      /dev/shm/psm_4199bf8a
  new: 77c99c527000-77c99c528000 rw-p 00000000 00:00 0 
  new: 77c99c528000-77c99c529000 rw-s 00000000 00:01 179376                     /dev/zero (deleted)
one read of /proc/self/maps: 47.7 us (median-free mean of 2000)
```

`run-replay.sh`'s output, with the same lines cut:

```text
== git: 42b56789  python: 3.12.14 -  Linux 7.3.9
== run 1: purba test_replay.py
test_replay.py::test_anonymous_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_anonymous_second_writes passed
test_replay.py::test_private_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_shared_memory_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_file_by_name_both_write project error: [readings-differ] assert append("b") == 2 holds after the expectations before it, and not when read alone
test_replay.py::test_file_by_name_second_writes project error: [readings-differ] assert append("b") == 1 holds after the expectations before it, and not when read alone
6 cases: 1 passed, 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q
exit 4
== /tmp/f1.txt after run 1: a b b 
== run 2: purba test_replay.py
test_replay.py::test_anonymous_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_anonymous_second_writes passed
test_replay.py::test_private_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_shared_memory_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_file_by_name_both_write project error: [readings-differ] assert append("b") == 2 holds after the expectations before it, and not when read alone
test_replay.py::test_file_by_name_second_writes project error: [readings-differ] assert append("b") == 1 holds after the expectations before it, and not when read alone
6 cases: 1 passed, 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q
exit 4
== /tmp/f1.txt after run 2: a b b 
== run 3: purba test_replay.py
test_replay.py::test_anonymous_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_anonymous_second_writes passed
test_replay.py::test_private_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_shared_memory_both_write project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_replay.py::test_file_by_name_both_write project error: [readings-differ] assert append("b") == 2 holds after the expectations before it, and not when read alone
test_replay.py::test_file_by_name_second_writes project error: [readings-differ] assert append("b") == 1 holds after the expectations before it, and not when read alone
6 cases: 1 passed, 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q
exit 4
== /tmp/f1.txt after run 3: a b b 
```

</details>

Assisted-by: Claude:claude-opus-5-5
