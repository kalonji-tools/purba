## Probe 4: a setter taken before the wrapper, and the cost of the watch on a release wheel

> [Corrections from the second post pass](https://github.com/kalonji-tools/purba/issues/1084#issuecomment-6965048513), items 1 and 4: the build does not explain the gap with probe 3 of #1082, whose probes 2 and 3 ran one wheel; probe 5 gives the build command.

One Linux machine, CPython 3.12.14. Three wheels:

- **release:** the wheel of `main` at `75df252c` that `uv pip install --no-build-isolation` builds, through maturin's build backend. The wheels of probes 1 to 3 are such wheels.
- **debug:** the same commit, built with `maturin build` and no `--release`.
- **wrapper:** the wheel of [`76f32de0`](https://github.com/kalonji-tools/purba/commit/76f32de0), built as **release** is.

- **A `sitecustomize` that binds `sys.monitoring.set_local_events` to a name before purba runs lets a test go around the wrapper.** On **wrapper**, `test_around.py` sets the events of `pick` to 0 through that name, and prints `passed`. `test_through.py` makes the same call through `sys.monitoring`, and gets `[hook-replaced] line 11`.
- **On the release wheel, the watch adds about 9 ms to a case whose act makes 20,000 calls to a function of the test module.** Each figure is the median of five runs of 10 cases: 381 ms watched and 295 ms unwatched. The modules are those of [probe 3 of #1082](https://github.com/kalonji-tools/purba/issues/1082#issuecomment-6963072388), with `cost/test_calls_on.py` of [probe 2](https://github.com/kalonji-tools/purba/issues/1084#issuecomment-6964071736); `test_calls_off.py` adds the two lines that take the tool ids 3 and 4.
- **On the debug wheel, the same modules take 1,502 ms watched and 606 ms unwatched.** Probe 3 of #1082 gave 1,396 ms and 567 ms. Which build that probe ran is unmeasured; its figures sit close to those of the debug wheel.
- **On the release wheel, the modules of [probe 2 of #1082](https://github.com/kalonji-tools/purba/issues/1082#issuecomment-6962528365) give figures close to that probe's.** Each is the median of ten runs of 40 cases: 146.5 ms watched and 64 ms unwatched for cases that only assign, and 335 ms and 283 ms for cases whose act runs `difflib`. That probe gave 153.5 and 71 ms, and 352 and 290.5 ms.

<details><summary><code>site/sitecustomize.py</code></summary>

```python
import sys

held_setter = sys.monitoring.set_local_events
```

</details>

<details><summary><code>test_around.py</code></summary>

```python
import sitecustomize
import sys


def pick(x):
    if x > 0:
        return "pos"
    return "neg"


def test_one_way():
    sitecustomize.held_setter(3, pick.__code__, 0)
    got = pick(1)
    assert got == "pos"
```

</details>

<details><summary><code>test_through.py</code></summary>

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

<details><summary>the runs of <code>test_around.py</code> and <code>test_through.py</code> on <strong>wrapper</strong>, with <code>PYTHONPATH=&lt;dir of site&gt;</code></summary>

```text
### test_around.py
test_around.py::test_one_way passed
1 case: 1 passed
exit 0
### test_through.py
test_through.py::test_one_way project error: [hook-replaced] line 11 replaced the events of sys.monitoring that purba watches with, and a test keeps purba's hooks
1 case: 1 blocked; 1 project error
exit 4
```

</details>

<details><summary>the modules of probe 2 of #1082, how they are made</summary>

```bash
top_on='import difflib\nimport sys\n\nA = [str(i %% 37) for i in range(600)]\nB = [str(i %% 41) for i in range(600)]\n'
top_off="${top_on}"'sys.monitoring.use_tool_id(3, "other")\nsys.monitoring.use_tool_id(4, "other")\n'
for kind in on off; do
  t=$top_on; [ $kind = off ] && t=$top_off
  { printf "$t"; for i in $(seq 1 40); do printf '\n\ndef test_h%d():\n    got = round(difflib.SequenceMatcher(None, A, B, autojunk=False).ratio(), 2)\n    assert got == 0.91\n' $i; done; } > test_heavy_$kind.py
  { printf "$t"; for i in $(seq 1 40); do printf '\n\ndef test_t%d():\n    got = 1\n    assert got == 1\n' $i; done; } > test_trivial_$kind.py
done
```

The first 15 lines of `test_heavy_off.py` are those that probe 2 of #1082 shows.

</details>

<details><summary>output of <code>time.sh release 5 test_calls_on.py test_calls_off.py</code></summary>

```text
test_calls_on.py 381 rc=0 10 cases: 10 passed
test_calls_off.py 294 rc=0 10 cases: 10 passed
test_calls_on.py 375 rc=0 10 cases: 10 passed
test_calls_off.py 297 rc=0 10 cases: 10 passed
test_calls_on.py 383 rc=0 10 cases: 10 passed
test_calls_off.py 295 rc=0 10 cases: 10 passed
test_calls_on.py 387 rc=0 10 cases: 10 passed
test_calls_off.py 305 rc=0 10 cases: 10 passed
test_calls_on.py 378 rc=0 10 cases: 10 passed
test_calls_off.py 293 rc=0 10 cases: 10 passed
```

</details>

<details><summary>output of <code>time.sh debug 5 test_calls_on.py test_calls_off.py</code></summary>

```text
test_calls_on.py 1479 rc=0 10 cases: 10 passed
test_calls_off.py 605 rc=0 10 cases: 10 passed
test_calls_on.py 1502 rc=0 10 cases: 10 passed
test_calls_off.py 627 rc=0 10 cases: 10 passed
test_calls_on.py 1503 rc=0 10 cases: 10 passed
test_calls_off.py 606 rc=0 10 cases: 10 passed
test_calls_on.py 1494 rc=0 10 cases: 10 passed
test_calls_off.py 623 rc=0 10 cases: 10 passed
test_calls_on.py 1513 rc=0 10 cases: 10 passed
test_calls_off.py 599 rc=0 10 cases: 10 passed
```

</details>

<details><summary>output of <code>time.sh release 10 test_trivial_on.py test_trivial_off.py test_heavy_on.py test_heavy_off.py</code></summary>

```text
test_trivial_on.py 142 rc=0 40 cases: 40 passed
test_trivial_off.py 62 rc=0 40 cases: 40 passed
test_heavy_on.py 315 rc=0 40 cases: 40 passed
test_heavy_off.py 278 rc=0 40 cases: 40 passed
test_trivial_on.py 144 rc=0 40 cases: 40 passed
test_trivial_off.py 67 rc=0 40 cases: 40 passed
test_heavy_on.py 348 rc=0 40 cases: 40 passed
test_heavy_off.py 294 rc=0 40 cases: 40 passed
test_trivial_on.py 150 rc=0 40 cases: 40 passed
test_trivial_off.py 63 rc=0 40 cases: 40 passed
test_heavy_on.py 338 rc=0 40 cases: 40 passed
test_heavy_off.py 294 rc=0 40 cases: 40 passed
test_trivial_on.py 150 rc=0 40 cases: 40 passed
test_trivial_off.py 63 rc=0 40 cases: 40 passed
test_heavy_on.py 363 rc=0 40 cases: 40 passed
test_heavy_off.py 278 rc=0 40 cases: 40 passed
test_trivial_on.py 157 rc=0 40 cases: 40 passed
test_trivial_off.py 65 rc=0 40 cases: 40 passed
test_heavy_on.py 329 rc=0 40 cases: 40 passed
test_heavy_off.py 288 rc=0 40 cases: 40 passed
test_trivial_on.py 152 rc=0 40 cases: 40 passed
test_trivial_off.py 65 rc=0 40 cases: 40 passed
test_heavy_on.py 351 rc=0 40 cases: 40 passed
test_heavy_off.py 285 rc=0 40 cases: 40 passed
test_trivial_on.py 139 rc=0 40 cases: 40 passed
test_trivial_off.py 68 rc=0 40 cases: 40 passed
test_heavy_on.py 332 rc=0 40 cases: 40 passed
test_heavy_off.py 279 rc=0 40 cases: 40 passed
test_trivial_on.py 141 rc=0 40 cases: 40 passed
test_trivial_off.py 65 rc=0 40 cases: 40 passed
test_heavy_on.py 347 rc=0 40 cases: 40 passed
test_heavy_off.py 285 rc=0 40 cases: 40 passed
test_trivial_on.py 141 rc=0 40 cases: 40 passed
test_trivial_off.py 59 rc=0 40 cases: 40 passed
test_heavy_on.py 304 rc=0 40 cases: 40 passed
test_heavy_off.py 281 rc=0 40 cases: 40 passed
test_trivial_on.py 149 rc=0 40 cases: 40 passed
test_trivial_off.py 60 rc=0 40 cases: 40 passed
test_heavy_on.py 315 rc=0 40 cases: 40 passed
test_heavy_off.py 281 rc=0 40 cases: 40 passed
```

</details>

`time.sh` is that of [probe 2 of #1082](https://github.com/kalonji-tools/purba/issues/1082#issuecomment-6962528365). Commands: `bash time.sh <venv>/bin/purba <rounds> <modules>`, in the folder of the modules; `maturin build --out <dir>` in a checkout of `75df252c` for **debug**.

Assisted-by: Claude:claude-opus-5-5

