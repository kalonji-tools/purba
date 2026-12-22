## Probe: what execution leaves unwatched while a case runs

The wheel built from `main` at [`b2e363ab`](https://github.com/kalonji-tools/purba/commit/b2e363ab0c54bcc3f7f08babbc30bbbde527de4b) with `maturin build`, on CPython 3.12.14, installed with `pip install --no-index` into a fresh venv. `run.sh` runs purba once on each module, under `timeout 20`, and prints its stdout, the bytes and text of its stderr, and its exit code. The output below writes `<prefix>` for the folder where CPython is installed; the byte counts are of the text before that change.

**Result:**

- **A test that replaces `warnings.showwarning` hides the line of its warning, and its verdict stays.** `test_warn_control.py` prints `UserWarning: loud` and passes. `test_warn_hidden.py` replaces it through a helper, prints no warning, and passes. `logging.captureWarnings(True)` replaces it too, and its test passes, with an empty stderr. Each run exits 0.
- **A function that a test registers with `os.register_at_fork` runs at the fork of a check that purba reads alone.** `test_at_fork` gets `[readings-differ] assert got == [] holds after the expectations before it, and not when read alone`, and the run exits 4. A test that assigns to `os.fork` gets `[patched-name]` first.
- **A hook that code purba does not watch sets is refused as any other.** `functools.partial(setattr, threading, "excepthook", print)()` sets the hook from C, and gets `[hook-replaced] line 9 replaced threading.excepthook`.
- **A thread that is not a daemon and that a test leaves alive holds the run before the line of that test,** as [an interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/b2e363ab/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md?plain=1#L57) says. Under `timeout 4`, the line of `test_forever` prints only after the SIGTERM, at 4,008 ms, and `test_next` is unreached. A thread that raises after the test ends gives `project error: thread Thread-1 (late) raised ValueError: late`.
- **Two acts in one test are refused.** Two expectations that each call the code under test give `[readings-differ]`. An assert between two acts gives `[assert-before-expectation] line 19: an assert ran in the act`.
- **The watch costs about 1 ms a case for 4 ms of library code.** 40 cases that each run `difflib.SequenceMatcher` on two lists of 600 items take 329 to 363 ms. 40 cases that only assign take 148 to 157 ms. One call of the same work in plain Python takes 3.7 ms at best and 4.0 ms at the median. So each case costs about 4.8 ms more, about 1 ms more than its work. This is a judgement: the two modules differ only in the code that the act runs, and not in their forks or readings.

<details><summary><code>test_showwarning.py</code></summary>

```python
import logging
import warnings


def test_capture():
    logging.captureWarnings(True)
    warnings.warn("loud")
    got = 1
    assert got == 1


def test_after():
    got = warnings.showwarning.__module__
    assert got == "warnings"
```

</details>

<details><summary><code>test_warn_control.py</code></summary>

```python
import warnings


def test_plain():
    warnings.warn("loud")
    got = 1
    assert got == 1
```

</details>

<details><summary><code>test_warn_hidden.py</code></summary>

```python
import warnings


def quiet(*args, **kwargs):
    return None


def install():
    warnings.showwarning = quiet


def test_hidden():
    install()
    warnings.warn("loud")
    got = 1
    assert got == 1
```

</details>

<details><summary><code>test_fork.py</code></summary>

```python
import os

seen = []


def test_at_fork():
    os.register_at_fork(after_in_child=lambda: seen.append(1))
    got = seen
    assert got == []
    assert got == []


def test_patch_fork():
    os.fork = lambda: 0
    got = 1
    assert got == 1
    assert got == 1
```

</details>

<details><summary><code>test_cset.py</code></summary>

```python
import functools
import threading

def boom():
    raise ValueError("thread")


def test_c_sets_hook():
    functools.partial(setattr, threading, "excepthook", print)()
    t = threading.Thread(target=boom)
    t.start()
    t.join()
    got = 1
    assert got == 1
```

</details>

<details><summary><code>test_thread.py</code></summary>

```python
import threading
import time


def late():
    time.sleep(0.3)
    raise ValueError("late")


def forever():
    while True:
        time.sleep(0.05)


def test_late():
    threading.Thread(target=late).start()
    got = 1
    assert got == 1


def test_forever():
    threading.Thread(target=forever).start()
    got = 1
    assert got == 1
```

</details>

<details><summary><code>test_forever_only.py</code></summary>

```python
import threading
import time


def forever():
    while True:
        time.sleep(0.05)


def test_forever():
    threading.Thread(target=forever).start()
    got = 1
    assert got == 1


def test_next():
    got = 2
    assert got == 2
```

</details>

<details><summary><code>test_two_acts.py</code></summary>

```python
class Counter:
    def __init__(self):
        self.n = 0

    def bump(self):
        self.n += 1
        return self.n


def test_two_reads():
    c = Counter()
    assert c.bump() == 1
    assert c.bump() == 2


def test_act_after():
    c = Counter()
    got = c.bump()
    assert got == 1
    got = c.bump()
    assert got == 2
```

</details>

<details><summary><code>run.sh</code></summary>

```bash
#!/usr/bin/env bash
# run.sh <purba> <module...>: prints each run's stdout, stderr bytes and text, and exit code.
P=$1; shift
for f in "$@"; do
  echo "### $f"
  timeout 20 "$P" "$f" >out.txt 2>err.txt; rc=$?
  cat out.txt; echo "--- stderr ($(wc -c <err.txt) bytes)"; cat err.txt
  echo "--- exit $rc"
done
```

</details>

<details><summary><code>stamp.sh</code></summary>

```bash
#!/usr/bin/env bash
# stamp.sh <purba> <module> <seconds>: prints each line of stdout and stderr with the ms since start, then the exit code.
t0=$(date +%s%N)
timeout "$3" "$1" "$2" > >(while IFS= read -r l; do echo "+$(( ($(date +%s%N)-t0)/1000000 )) ms  $l"; done) 2>&1
rc=$?
sleep 0.2
echo "exit $rc"
```

</details>

<details><summary>cost: <code>work.py</code>, the head of <code>test_heavy.py</code>, and the times</summary>

```python
import difflib, time
A = [str(i % 37) for i in range(600)]
B = [str(i % 41) for i in range(600)]
def act():
    return round(difflib.SequenceMatcher(None, A, B, autojunk=False).ratio(), 2)
print(act())
ts = []
for _ in range(20):
    t = time.perf_counter(); act(); ts.append(time.perf_counter() - t)
print(f"plain python, one call: best {min(ts)*1000:.1f} ms, median {sorted(ts)[10]*1000:.1f} ms")
```

```python
import difflib
A = [str(i % 37) for i in range(600)]
B = [str(i % 41) for i in range(600)]


def test_h1():
    got = round(difflib.SequenceMatcher(None, A, B, autojunk=False).ratio(), 2)
    assert got == 0.91


def test_h2():
    got = round(difflib.SequenceMatcher(None, A, B, autojunk=False).ratio(), 2)
# … 40 tests in all; test_trivial.py holds 40 of: got = 1, assert got == 1
```

```text
0.91
plain python, one call: best 3.7 ms, median 4.0 ms
test_trivial.py 157 ms rc=0
test_heavy.py 351 ms rc=0
test_trivial.py 148 ms rc=0
test_heavy.py 340 ms rc=0
test_trivial.py 157 ms rc=0
test_heavy.py 363 ms rc=0
test_trivial.py 153 ms rc=0
test_heavy.py 329 ms rc=0
test_trivial.py 157 ms rc=0
test_heavy.py 347 ms rc=0
```

</details>

<details><summary>output of <code>run.sh</code>, <code>stamp.sh</code> and the warning runs</summary>

```text
### test_showwarning.py
test_showwarning.py::test_capture passed
test_showwarning.py::test_after passed
2 cases: 2 passed
--- stderr (0 bytes)
--- exit 0
### test_fork.py
test_fork.py::test_patch_fork project error: [patched-name] line 14 patches os.fork, and a stand-in enters a test as an argument
test_fork.py::test_at_fork project error: [readings-differ] assert got == [] holds after the expectations before it, and not when read alone
2 cases: 2 blocked; 2 project errors
--- stderr (0 bytes)
--- exit 4
### test_cset.py
test_cset.py::test_c_sets_hook project error: [hook-replaced] line 9 replaced threading.excepthook, and a test keeps purba's hooks
test_cset.py::test_c_sets_hook project error: thread Thread-1 (boom) raised ValueError: thread
1 case: 1 blocked; 2 project errors
--- stderr (463 bytes)
Exception in thread Thread-1 (boom):
Traceback (most recent call last):
  File "<prefix>/lib/python3.12/threading.py", line 1075, in _bootstrap_inner
    self.run()
  File "<prefix>/lib/python3.12/threading.py", line 1012, in run
    self._target(*self._args, **self._kwargs)
  File "test_cset.py", line 5, in boom
    raise ValueError("thread")
ValueError: thread
--- exit 4
### test_thread.py
test_thread.py::test_late passed
test_thread.py::test_late project error: thread Thread-1 (late) raised ValueError: late
test_thread.py::test_forever passed
2 cases: 2 passed; 1 project error
--- stderr (521 bytes)
Exception in thread Thread-1 (late):
Traceback (most recent call last):
  File "<prefix>/lib/python3.12/threading.py", line 1075, in _bootstrap_inner
    self.run()
  File "<prefix>/lib/python3.12/threading.py", line 1012, in run
    self._target(*self._args, **self._kwargs)
  File "test_thread.py", line 7, in late
    raise ValueError("late")
ValueError: late
purba: interrupt: SIGTERM; a second interrupt exits at once
--- exit 124
### test_two_acts.py
test_two_acts.py::test_two_reads project error: [readings-differ] assert c.bump() == 2 holds after the expectations before it, and not when read alone
test_two_acts.py::test_act_after project error: [assert-before-expectation] line 19: an assert ran in the act; one test checks one state; check this state in a test of its own
2 cases: 2 blocked; 2 project errors
--- stderr (0 bytes)
--- exit 4
### stamp.sh ../v/bin/purba test_forever_only.py 4
+4005 ms  purba: interrupt: SIGTERM; a second interrupt exits at once
+4008 ms  test_forever_only.py::test_forever passed
+4010 ms  2 cases: 1 passed, 1 unreached
exit 124
### test_warn_control.py
test_warn_control.py:5: UserWarning: loud
  warnings.warn("loud")
test_warn_control.py::test_plain passed
1 case: 1 passed
exit 0
### test_warn_hidden.py
test_warn_hidden.py::test_hidden passed
1 case: 1 passed
exit 0
```

</details>

Assisted-by: Claude:claude-opus-5-5
