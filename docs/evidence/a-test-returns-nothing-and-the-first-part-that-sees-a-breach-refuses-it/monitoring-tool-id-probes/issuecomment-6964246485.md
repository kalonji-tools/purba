## Probe 3: the cost of the wrapper

> [The corrections](https://github.com/kalonji-tools/purba/issues/1084#issuecomment-6964498987), items 5 and 7: each median is of five runs of 10 cases; "each step reads one flag" rests on `paths.rs` L577 and `thread.rs` L167 at `b924cf0f`.

The wheel of [`76f32de0`](https://github.com/kalonji-tools/purba/commit/76f32de0) beside the wheel of `main` at `75df252c`, on CPython 3.12.14, on the machine of [probe 2](https://github.com/kalonji-tools/purba/issues/1084#issuecomment-6964071736). `cost.sh` and the two modules are those of probe 2. Each run passed its 10 cases.

**The wrapper adds no time that the medians can tell from the noise.** Medians of 10 cases: 387 ms on `main` and 391 ms on `76f32de0` for `test_calls_on.py`; 396 ms and 395 ms for `test_calls_wide.py`. Neither module calls `sys.monitoring.set_local_events`, so the wrapper's own reading of the events runs at no call here; each step reads one flag.

<details><summary>output of <code>cost.sh main 76f32de0 5 test_calls_on.py test_calls_wide.py</code></summary>

```text
main test_calls_on.py 377 rc=0 10 cases: 10 passed
76f32de0 test_calls_on.py 389 rc=0 10 cases: 10 passed
main test_calls_wide.py 391 rc=0 10 cases: 10 passed
76f32de0 test_calls_wide.py 388 rc=0 10 cases: 10 passed
main test_calls_on.py 392 rc=0 10 cases: 10 passed
76f32de0 test_calls_on.py 395 rc=0 10 cases: 10 passed
main test_calls_wide.py 394 rc=0 10 cases: 10 passed
76f32de0 test_calls_wide.py 414 rc=0 10 cases: 10 passed
main test_calls_on.py 387 rc=0 10 cases: 10 passed
76f32de0 test_calls_on.py 391 rc=0 10 cases: 10 passed
main test_calls_wide.py 396 rc=0 10 cases: 10 passed
76f32de0 test_calls_wide.py 395 rc=0 10 cases: 10 passed
main test_calls_on.py 381 rc=0 10 cases: 10 passed
76f32de0 test_calls_on.py 406 rc=0 10 cases: 10 passed
main test_calls_wide.py 419 rc=0 10 cases: 10 passed
76f32de0 test_calls_wide.py 388 rc=0 10 cases: 10 passed
main test_calls_on.py 411 rc=0 10 cases: 10 passed
76f32de0 test_calls_on.py 387 rc=0 10 cases: 10 passed
main test_calls_wide.py 398 rc=0 10 cases: 10 passed
76f32de0 test_calls_wide.py 396 rc=0 10 cases: 10 passed
```

</details>

Command: `bash cost.sh <main venv>/bin/purba <venv>/bin/purba 5 test_calls_on.py test_calls_wide.py`, in the folder of the modules. `cost.sh` names the second wheel `branch`; the output above names it by its commit.

Assisted-by: Claude:claude-opus-5-5

