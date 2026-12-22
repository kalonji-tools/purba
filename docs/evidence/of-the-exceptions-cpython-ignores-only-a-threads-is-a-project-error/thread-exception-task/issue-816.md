## Task

**Make an exception raised in a thread that `_thread.start_new_thread` started a project error, as one from a `threading.Thread` is.**
File: `crates/execution/src/thread.rs`

**Done when** purba runs `test_rawthread.py` below, prints a project error of `test_one` that names the `ValueError`, and does not exit 0.

## The claim that is false

`docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md:49` says:

> A thread's exception is a project error of the test or the load that left the thread alive.

## What it actually does

Against `main` at `03d2170`, on the wheel that `mise run test:wheel` builds.

`test_rawthread.py`:

```python
import _thread, time
def boom():
    raise ValueError("from a raw thread")
def test_one():
    _thread.start_new_thread(boom, ())
    time.sleep(0.2)
    assert True
```

```
$ purba test_rawthread.py
Exception ignored in thread started by: <function boom at 0x78310add39c0>
Traceback (most recent call last):
  File "test_rawthread.py", line 3, in boom
    raise ValueError("from a raw thread")
ValueError: from a raw thread
test_rawthread.py::test_one passed
1 test: 1 passed
exit 0
```

purba takes the place of `threading.excepthook` only (`crates/execution/src/thread.rs:99-113`).
CPython hands the exception of a thread that `_thread` started to `sys.unraisablehook`, which prints `Exception ignored in thread started by`, and purba reads none of it.
The spec decides which entries of `sys.unraisablehook` count. `an-interrupt-puts-back-no-more-than-a-normal-end-does.md:25` rejected a hook after the count that would hide the error of a test's `atexit` function.

## Where it came from

The `/improve` of 2026-11-06 found it on `78232b7`. It reproduces on `03d2170`.

Assisted-by: Claude:claude-opus-5-5

