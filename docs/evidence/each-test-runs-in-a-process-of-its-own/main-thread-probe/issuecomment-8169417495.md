## Probe 8: `breakpoint()` under debugpy, and test 9 on 3.12

The last reader of the post pass found both faults on [`37d9c681`](https://github.com/kalonji-tools/purba/commit/37d9c681a35443b1b3dbf91b0887a0289144e64f). Linux. The wheel "the head" has the crates of that commit.

### What a debugger does in an `atexit` function of a test

The body and a record said that `breakpoint()` still stops there. That holds for `pdb` alone, which is all that [probe 5](https://github.com/kalonji-tools/purba/pull/1945#issuecomment-8168957873) ran. debugpy 1.8.23, on CPython 3.12.15, 3.13.13, 3.14.4 and 3.15.3, 3 runs of each cell on each version:

| under debugpy | `f6816afa` | the head | plain Python |
|---|---|---|---|
| a breakpoint that the editor sets there | stops in 12 of 12 runs | stops in 0 of 12 | stops in 0 of 12 |
| a `breakpoint()` call there | stops in 12 of 12 runs | **stops in 0 of 12** | stops in 0 of 12 |

Each run exits 0, and the function runs to its end. On `f6816afa`, one more run on 3.15.3 does not count, because the client did not connect.

```bash
python -Xfrozen_modules=off -m debugpy --listen 127.0.0.1:<port> --wait-for-client purba test_end.py
```

The module of the second row. The first row has no `breakpoint()` line, and the client sets a breakpoint at the `print` after it.

```python
import atexit
import threading
import time


def ended() -> None:
    first = 1
    breakpoint()
    print("first", first)
    time.sleep(0.6)
    second = 2
    print("second", second)


def test_one() -> None:
    atexit.register(ended)
    got = 41
    assert got == 41
```

### Test 9

On 3.12, purba finds the mark in `_tstate_lock`, which the test did not hide. [`23d6153a`](https://github.com/kalonji-tools/purba/commit/23d6153a29378f19bd7eb42d13ba1a6d78943e46) hides it too. bats 1.14.0, on CPython 3.12.15, 3.13.13, 3.14.4 and 3.14.10 free-threaded:

```bash
bats --tap --filter "finds no way to mark the main thread" tests/zygote.bats
```

| the wheel | the result on each version |
|---|---|
| `f6816afa`, with none of this change | passes |
| the crates of `ffd1cb3b`, which call `_set_done` on any object | **fails** |
| the head | passes |

On `ffd1cb3b` with 3.12.15:

```text
1..1
not ok 1 the error of a thread charges the test when purba finds no way to mark the main thread
# (in test file tests/zygote.bats, line 526)
#   `run -4 --separate-stderr purba test_late.py' failed, expected exit code 4, got 0
# test_late.py::test_one passed
#     ⚠ line 8 reads the private name _os_thread_handle
#     ⚠ line 8 reads the private name _handle
#     ⚠ line 9 reads the private name _tstate_lock
# 1 case: 1 passed
```

macOS did not run.

Assisted-by: Claude:claude-opus-5-6
