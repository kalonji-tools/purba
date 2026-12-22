## Probe 2: the watch on and off, and what `showwarning` cannot hide

The same wheel as [the first probe](https://github.com/kalonji-tools/purba/issues/1082#issuecomment-6962099556): `main` at [`b2e363ab`](https://github.com/kalonji-tools/purba/commit/b2e363ab0c54bcc3f7f08babbc30bbbde527de4b), CPython 3.12.14. The post pass of the pull request found three claims of the first probe that it did not decide, and this probe decides them.

**Result:**

- **The watch adds about 1.5 to 2 ms to each case, with or without library code in its act.** By the medians, it adds 82 ms to 40 trivial cases and 62 ms to 40 cases of `difflib`. `time.sh` runs four modules of 40 cases in turn, ten rounds. A module that takes the tool ids 3 and 4 of `sys.monitoring` as it loads gives execution no id, so nothing is watched, as [`tool` in `paths.rs`](https://github.com/kalonji-tools/purba/blob/b2e363ab/crates/execution/src/paths.rs?plain=1#L423-L443) shows. The modules differ only in those two lines. Trivial cases: 147 to 165 ms, median 153 ms watched, 67 to 75 ms, median 71 ms not. Cases that run 4 ms of `difflib`: 331 to 368 ms, median 352 ms watched, 271 to 298 ms, median 290 ms not. Each of the 40 runs passed its 40 cases.
- **This replaces the line of the first probe on cost.** That line compared two modules that also differ at their top, and timed the work of `difflib` warm in one process. Its "about 1 ms more than its work" is not what this probe measures.
- **A module that takes the tool ids 3 and 4 passes a test that execution refuses otherwise.** `test_oneway.py` gets `[second-path]` and exits 4. `test_oneway_off.py` is the same test after two lines that take the ids, and it prints `passed` and exits 0.
- **A test that replaces `warnings.showwarning` cannot hide `PYTHONWARNINGS=error`.** Under it, the hidden test gives `raised: UserWarning: loud`, as the control does: the filter raises before `showwarning` runs. A replacement that raises gives `raised: RuntimeError: shown`. `warn2.sh` holds the commands of the warning runs, which the first probe did not show.

<details><summary><code>test_oneway.py</code></summary>

```python
def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_oneway_off.py</code></summary>

```python
import sys

sys.monitoring.use_tool_id(3, "other")
sys.monitoring.use_tool_id(4, "other")


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_warn_raise.py</code></summary>

```python
import warnings


def loud(*args, **kwargs):
    raise RuntimeError("shown")


def install():
    warnings.showwarning = loud


def test_raising():
    install()
    warnings.warn("loud")
    got = 1
    assert got == 1
```

</details>

<details><summary><code>test_heavy_off.py</code>, its first 15 lines</summary>

```python
import difflib
import sys

A = [str(i % 37) for i in range(600)]
B = [str(i % 41) for i in range(600)]
sys.monitoring.use_tool_id(3, "other")
sys.monitoring.use_tool_id(4, "other")


def test_h1():
    got = round(difflib.SequenceMatcher(None, A, B, autojunk=False).ratio(), 2)
    assert got == 0.91


def test_h2():
# … 40 tests in all
```

`test_heavy_on.py` is the same without the two lines of `sys.monitoring`. `test_trivial_on.py` and `test_trivial_off.py` hold the same top, and 40 tests of `got = 1`, `assert got == 1`.

</details>

<details><summary><code>time.sh</code></summary>

```bash
#!/usr/bin/env bash
# time.sh <purba> <rounds> <module...>: runs the modules in turn, once each per round, and prints the ms of each run and its last line.
P=$1; N=$2; shift 2
for r in $(seq 1 "$N"); do
  for f in "$@"; do
    s=$(date +%s%N); "$P" "$f" >last.txt 2>&1; rc=$?; e=$(date +%s%N)
    echo "$f $(( (e-s)/1000000 )) rc=$rc $(tail -1 last.txt)"
  done
done
```

</details>

<details><summary><code>oneway.sh</code></summary>

```bash
#!/usr/bin/env bash
# oneway.sh <purba>: runs one test whose helper goes one way, without and with tool ids 3 and 4 taken.
for f in test_oneway.py test_oneway_off.py; do echo "### $f"; "$1" "$f" 2>&1; echo "exit $?"; done
```

</details>

<details><summary><code>warn2.sh</code></summary>

```bash
#!/usr/bin/env bash
# warn2.sh <purba>: runs each warning module plainly, then under PYTHONWARNINGS=error, and prints stdout, stderr and the exit code.
P=$1
for f in test_warn_raise.py test_warn_hidden.py test_warn_control.py; do
  echo "### $f"; "$P" "$f" 2>&1; echo "exit $?"
  echo "### PYTHONWARNINGS=error $f"; PYTHONWARNINGS=error "$P" "$f" 2>&1; echo "exit $?"
done
```

</details>

<details><summary>output of <code>time.sh ../../v/bin/purba 10 test_trivial_on.py test_trivial_off.py test_heavy_on.py test_heavy_off.py</code></summary>

```text
test_trivial_on.py 153 rc=0 40 cases: 40 passed
test_trivial_off.py 74 rc=0 40 cases: 40 passed
test_heavy_on.py 340 rc=0 40 cases: 40 passed
test_heavy_off.py 288 rc=0 40 cases: 40 passed
test_trivial_on.py 147 rc=0 40 cases: 40 passed
test_trivial_off.py 71 rc=0 40 cases: 40 passed
test_heavy_on.py 346 rc=0 40 cases: 40 passed
test_heavy_off.py 298 rc=0 40 cases: 40 passed
test_trivial_on.py 150 rc=0 40 cases: 40 passed
test_trivial_off.py 71 rc=0 40 cases: 40 passed
test_heavy_on.py 353 rc=0 40 cases: 40 passed
test_heavy_off.py 294 rc=0 40 cases: 40 passed
test_trivial_on.py 151 rc=0 40 cases: 40 passed
test_trivial_off.py 67 rc=0 40 cases: 40 passed
test_heavy_on.py 351 rc=0 40 cases: 40 passed
test_heavy_off.py 297 rc=0 40 cases: 40 passed
test_trivial_on.py 165 rc=0 40 cases: 40 passed
test_trivial_off.py 75 rc=0 40 cases: 40 passed
test_heavy_on.py 354 rc=0 40 cases: 40 passed
test_heavy_off.py 288 rc=0 40 cases: 40 passed
test_trivial_on.py 154 rc=0 40 cases: 40 passed
test_trivial_off.py 70 rc=0 40 cases: 40 passed
test_heavy_on.py 368 rc=0 40 cases: 40 passed
test_heavy_off.py 287 rc=0 40 cases: 40 passed
test_trivial_on.py 164 rc=0 40 cases: 40 passed
test_trivial_off.py 71 rc=0 40 cases: 40 passed
test_heavy_on.py 353 rc=0 40 cases: 40 passed
test_heavy_off.py 284 rc=0 40 cases: 40 passed
test_trivial_on.py 159 rc=0 40 cases: 40 passed
test_trivial_off.py 68 rc=0 40 cases: 40 passed
test_heavy_on.py 331 rc=0 40 cases: 40 passed
test_heavy_off.py 271 rc=0 40 cases: 40 passed
test_trivial_on.py 156 rc=0 40 cases: 40 passed
test_trivial_off.py 74 rc=0 40 cases: 40 passed
test_heavy_on.py 362 rc=0 40 cases: 40 passed
test_heavy_off.py 293 rc=0 40 cases: 40 passed
test_trivial_on.py 147 rc=0 40 cases: 40 passed
test_trivial_off.py 73 rc=0 40 cases: 40 passed
test_heavy_on.py 350 rc=0 40 cases: 40 passed
test_heavy_off.py 296 rc=0 40 cases: 40 passed
```

</details>

<details><summary>output of <code>oneway.sh</code> and <code>warn2.sh</code></summary>

```text
### test_oneway.py
test_oneway.py::test_one_way project error: [second-path] line 8 reaches line 2 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 8 reaches line 4 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_oneway_off.py
test_oneway_off.py::test_one_way passed
1 case: 1 passed
exit 0
### test_warn_raise.py
test_warn_raise.py::test_raising raised: RuntimeError: shown
    raised in loud() at test_warn_raise.py:5
1 case: 1 raised
exit 4
### PYTHONWARNINGS=error test_warn_raise.py
test_warn_raise.py::test_raising raised: UserWarning: loud
1 case: 1 raised
exit 4
### test_warn_hidden.py
test_warn_hidden.py::test_hidden passed
1 case: 1 passed
exit 0
### PYTHONWARNINGS=error test_warn_hidden.py
test_warn_hidden.py::test_hidden raised: UserWarning: loud
1 case: 1 raised
exit 4
### test_warn_control.py
test_warn_control.py:5: UserWarning: loud
  warnings.warn("loud")
test_warn_control.py::test_plain passed
1 case: 1 passed
exit 0
### PYTHONWARNINGS=error test_warn_control.py
test_warn_control.py::test_plain raised: UserWarning: loud
1 case: 1 raised
exit 4
```

</details>

Assisted-by: Claude:claude-opus-5-5
