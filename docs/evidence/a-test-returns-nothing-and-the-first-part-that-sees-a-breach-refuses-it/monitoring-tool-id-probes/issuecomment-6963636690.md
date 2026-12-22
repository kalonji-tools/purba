## Probe: the tool ids of `sys.monitoring` that execution watches with

> [The corrections](https://github.com/kalonji-tools/purba/issues/1084#issuecomment-6964498987), item 3: the output of `clear_check.py` on 3.12 below leaves out its first line, `3.12.14 free_tool_id -> 32 tool: None`.

The wheel of `main` at `75df252c`, built with maturin into one venv of CPython 3.12.14 and one of CPython 3.14.4, on one Linux machine. `ids.sh` runs each module below with each wheel.

- **Three shapes pass a test that the control refuses, on both versions.** `test_a_control.py` gets `[second-path]` and exits 4. `test_b_both.py` takes the tool ids 3 and 4 as it loads, `test_e_local.py` sets the events of tool 3 on `pick` to 0, and the control runs under a `sitecustomize` that takes 3 and 4 before the module loads. Each prints `passed` and exits 0.
- **A module that takes the tool id 3 alone is refused, as the control is.** `test_c_three.py` gets `[second-path]`: execution takes the tool id 4.
- **A test that frees tool 3, clears it, or removes its callbacks is refused, though by a line that names the wrong cause.** `test_f_callback.py`, `test_i_free3.py` on 3.14 and `test_j_clear3.py` on 3.14 get `[second-path] line 12 did not run` or `line 13 did not run`, and that line ran. On 3.12, `free_tool_id` leaves the events and callbacks in place, so `test_i_free3.py` gets the refusal of the control. 3.12 has no `clear_tool_id`, so `test_j_clear3.py` gives `raised: AttributeError`.
- **On 3.14, `get_local_events` still gives the events of a function after `free_tool_id` or `clear_tool_id`.** `clear_check.py` prints `32`, the event `LINE`, after each.
- **A module that takes 3 and 4 and frees both as it loads is refused, as the control is.** `test_g_released.py`.

`test_d_free.py` frees through `and`/`or`, which is a branch of its own: its `line 11 went one way only` comes from that, and not from the tool. `test_i_free3.py` is the same test without it.

<details><summary><code>test_a_control.py</code></summary>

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

<details><summary><code>test_b_both.py</code></summary>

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

<details><summary><code>test_c_three.py</code></summary>

```python
import sys

sys.monitoring.use_tool_id(3, "other")


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_d_free.py</code></summary>

```python
import sys


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    sys.monitoring.free_tool_id(sys.monitoring.get_tool(3) == "purba" and 3 or 4)
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_e_local.py</code></summary>

```python
import sys


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    sys.monitoring.set_local_events(3, pick.__code__, 0)
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_f_callback.py</code></summary>

```python
import sys


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    for e in (sys.monitoring.events.BRANCH, sys.monitoring.events.LINE):
        sys.monitoring.register_callback(3, e, None)
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_g_released.py</code></summary>

```python
import sys

sys.monitoring.use_tool_id(3, "other")
sys.monitoring.use_tool_id(4, "other")
sys.monitoring.free_tool_id(3)
sys.monitoring.free_tool_id(4)


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_i_free3.py</code></summary>

```python
import sys


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    sys.monitoring.free_tool_id(3)
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_j_clear3.py</code></summary>

```python
import sys


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    sys.monitoring.clear_tool_id(3)
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>site/sitecustomize.py</code></summary>

```python
import sys
sys.monitoring.use_tool_id(3, "other")
sys.monitoring.use_tool_id(4, "other")
```

</details>

<details><summary><code>ids.sh</code></summary>

```bash
#!/usr/bin/env bash
# ids.sh <purba> <site dir>: runs each module of this probe, then the control
# module with a sitecustomize that takes the tool ids 3 and 4 before the run.
for f in test_a_control.py test_b_both.py test_c_three.py test_d_free.py \
  test_e_local.py test_f_callback.py test_g_released.py test_i_free3.py test_j_clear3.py; do
  echo "### $f"
  "$1" "$f" 2>&1
  echo "exit $?"
done
echo "### test_a_control.py, with PYTHONPATH=<site dir>"
PYTHONPATH="$2" "$1" test_a_control.py 2>&1
echo "exit $?"
```

</details>

<details><summary><code>clear_check.py</code></summary>

```python
import sys
m = sys.monitoring
def f(): pass
for how in ("free_tool_id", "clear_tool_id"):
    m.use_tool_id(3, "purba")
    m.set_local_events(3, f.__code__, m.events.LINE)
    getattr(m, how)(3)
    try:
        got = m.get_local_events(3, f.__code__)
    except Exception as e:
        got = repr(e)
    print(sys.version.split()[0], how, "->", got, "tool:", m.get_tool(3))
    if m.get_tool(3): m.free_tool_id(3)
```

</details>

<details><summary>output of <code>ids.sh</code>, CPython 3.12.14</summary>

```text
### test_a_control.py
test_a_control.py::test_one_way project error: [second-path] line 10 reaches line 4 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 10 reaches line 6 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_b_both.py
test_b_both.py::test_one_way passed
1 case: 1 passed
exit 0
### test_c_three.py
test_c_three.py::test_one_way project error: [second-path] line 13 reaches line 7 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 13 reaches line 9 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_d_free.py
test_d_free.py::test_one_way project error: [second-path] line 11 went one way only, and the lines before the first expectation take one path; [second-path] line 12 reaches line 5 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 12 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_e_local.py
test_e_local.py::test_one_way passed
1 case: 1 passed
exit 0
### test_f_callback.py
test_f_callback.py::test_one_way project error: [second-path] line 13 did not run, and the lines before the first expectation take one path; [second-path] line 13 reaches line 5 of pick, which did not run, and the lines before the first expectation take one path; [second-path] line 13 reaches line 6 of pick, which did not run, and the lines before the first expectation take one path; [second-path] line 13 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_g_released.py
test_g_released.py::test_one_way project error: [second-path] line 16 reaches line 10 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 16 reaches line 12 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_i_free3.py
test_i_free3.py::test_one_way project error: [second-path] line 12 reaches line 5 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 12 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_j_clear3.py
test_j_clear3.py::test_one_way raised: AttributeError: module 'sys.monitoring' has no attribute 'clear_tool_id'
1 case: 1 raised
exit 4
### test_a_control.py, with PYTHONPATH=<site dir>
test_a_control.py::test_one_way passed
1 case: 1 passed
exit 0
```

</details>

<details><summary>output of <code>ids.sh</code>, CPython 3.14.4</summary>

```text
### test_a_control.py
test_a_control.py::test_one_way project error: [second-path] line 10 reaches line 4 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 10 reaches line 6 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_b_both.py
test_b_both.py::test_one_way passed
1 case: 1 passed
exit 0
### test_c_three.py
test_c_three.py::test_one_way project error: [second-path] line 13 reaches line 7 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 13 reaches line 9 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_d_free.py
test_d_free.py::test_one_way project error: [second-path] line 11 went one way only, and the lines before the first expectation take one path; [second-path] line 12 did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_e_local.py
test_e_local.py::test_one_way passed
1 case: 1 passed
exit 0
### test_f_callback.py
test_f_callback.py::test_one_way project error: [second-path] line 13 did not run, and the lines before the first expectation take one path; [second-path] line 13 reaches line 5 of pick, which did not run, and the lines before the first expectation take one path; [second-path] line 13 reaches line 6 of pick, which did not run, and the lines before the first expectation take one path; [second-path] line 13 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_g_released.py
test_g_released.py::test_one_way project error: [second-path] line 16 reaches line 10 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 16 reaches line 12 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_i_free3.py
test_i_free3.py::test_one_way project error: [second-path] line 12 did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_j_clear3.py
test_j_clear3.py::test_one_way project error: [second-path] line 12 did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### test_a_control.py, with PYTHONPATH=<site dir>
test_a_control.py::test_one_way passed
1 case: 1 passed
exit 0
```

</details>

<details><summary>output of <code>clear_check.py</code></summary>

```text
AttributeError: module 'sys.monitoring' has no attribute 'clear_tool_id'. Did you mean: 'free_tool_id'?
3.14.4 free_tool_id -> 32 tool: None
3.14.4 clear_tool_id -> 32 tool: purba
```

</details>

Commands: `bash ids.sh <venv>/bin/purba <dir of sitecustomize.py>`, `<venv>/bin/python clear_check.py`, run in the folder of the modules.

Assisted-by: Claude:claude-opus-5-5

