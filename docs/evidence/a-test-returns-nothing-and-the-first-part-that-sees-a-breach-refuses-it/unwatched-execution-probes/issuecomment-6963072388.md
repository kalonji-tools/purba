## Probe 3: the watch on and off for an act that makes many calls

The same wheel as [probe 2](https://github.com/kalonji-tools/purba/issues/1082#issuecomment-6962528365): `main` at [`b2e363ab`](https://github.com/kalonji-tools/purba/commit/b2e363ab0c54bcc3f7f08babbc30bbbde527de4b), CPython 3.12.14, one machine. The third post pass of the pull request found that probe 2 timed no act that calls code of the test module many times.

**Result:** an act that makes 20,000 calls to a function of the test module takes about 83 ms more for each case when watched. `time.sh` of probe 2 runs the two modules in turn, five rounds. Ten cases take a median of 1,396 ms watched and 567 ms unwatched. The two modules differ only in the two lines that take the tool ids 3 and 4. Each of the 10 runs passed its 10 cases.

Execution watches each call that code of the case makes: [`PY_START` never switches off, and a `CALL` switches off only when its caller is not code of the case](https://github.com/kalonji-tools/purba/blob/b2e363ab/crates/execution/src/paths.rs?plain=1#L118-L123), as [`called`](https://github.com/kalonji-tools/purba/blob/b2e363ab/crates/execution/src/paths.rs?plain=1#L245-L258) decides.

<details><summary><code>test_calls_on.py</code>, its first 22 lines</summary>

```python
import sys


def add(a, b):
    return a + b


def test_c1():
    total = 0
    for i in range(20000):
        total = add(total, 1)
    assert total == 20000


def test_c2():
    total = 0
    for i in range(20000):
        total = add(total, 1)
    assert total == 20000


def test_c3():
# … 10 tests in all
```

`test_calls_off.py` adds `sys.monitoring.use_tool_id(3, "other")` and `sys.monitoring.use_tool_id(4, "other")` after `import sys`.

</details>

<details><summary>output of <code>time.sh ../../v/bin/purba 5 test_calls_on.py test_calls_off.py</code></summary>

```text
test_calls_on.py 1396 rc=0 10 cases: 10 passed
test_calls_off.py 558 rc=0 10 cases: 10 passed
test_calls_on.py 1384 rc=0 10 cases: 10 passed
test_calls_off.py 572 rc=0 10 cases: 10 passed
test_calls_on.py 1401 rc=0 10 cases: 10 passed
test_calls_off.py 554 rc=0 10 cases: 10 passed
test_calls_on.py 1404 rc=0 10 cases: 10 passed
test_calls_off.py 567 rc=0 10 cases: 10 passed
test_calls_on.py 1396 rc=0 10 cases: 10 passed
test_calls_off.py 574 rc=0 10 cases: 10 passed
```

</details>

Assisted-by: Claude:claude-opus-5-5
