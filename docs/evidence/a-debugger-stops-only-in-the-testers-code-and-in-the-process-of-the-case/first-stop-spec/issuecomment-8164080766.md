## Spec, read against `main` at `c565c0bb`

From CPython 3.13 on, the first stop of a case is at the line of the `breakpoint()`, as it is with no purba. The same holds for a debugger that a test starts through `pdb.Pdb().set_trace()`, which is one line late on 3.14 too.

```text
 purba loads the module    its tool watches PY_START and LINE of each function
        │
 breakpoint()
        │
 pdb   1. asks for each opcode of the function     Python notes it
       2. sys.settrace                             PY_START and LINE get a second tool
        │
 main    Python makes a table of tools, filled with 0: the request is lost ──► stops a line late
 after   the table is there since the load: the request stays ──► stops at breakpoint()
```

### Cause

The fault is CPython's, and it needs no purba.

- **`pdb` asks for each opcode first, and calls `sys.settrace` after it:** [`bdb.py` L404-L405](https://github.com/python/cpython/blob/v3.13.13/Lib/bdb.py#L404-L405).
- **purba's tool already watches [`PY_START`, `LINE` and more, L450-L454](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/paths.rs#L450-L454).** So `sys.settrace` gives these events a second tool. Python then makes a table with the tools of each opcode, and [fills it with 0, L1738-L1740](https://github.com/python/cpython/blob/v3.13.13/Python/instrumentation.c#L1738-L1740). The table for `LINE` [takes the tools that are there, L1625-L1627](https://github.com/python/cpython/blob/v3.13.13/Python/instrumentation.c#L1625-L1627).
- **A later stop is right** because the table is there by then.
- **`breakpoint()` is right on 3.14** because it does not call `sys.settrace` there: it [asks for the other backend, L2697](https://github.com/python/cpython/blob/v3.14.4/Lib/pdb.py#L2697). A `pdb.Pdb()` [takes `settrace` by default, L335](https://github.com/python/cpython/blob/v3.14.4/Lib/pdb.py#L335), and 3.14 [fills the table with 0 too, L1771](https://github.com/python/cpython/blob/v3.14.4/Python/instrumentation.c#L1771).

[Existing INSTRUCTION callbacks can be dropped when a second monitoring tool is added](https://github.com/python/cpython/issues/157900) reports it to CPython. Its [fix](https://github.com/python/cpython/pull/157901) is open. It cannot reach 3.13 as a bug fix, since [3.13.16 of 2026-10-01 was the last release for those](https://peps.python.org/pep-0719/).

<details><summary>The cause with no purba: a script and its output</summary>

`test_middle.py` is the one of this issue. The trace function stands for the one of `pdb`, and asks in the same order.

```python
import sys

import test_middle

mon = sys.monitoring
events = mon.events
code = test_middle.middle.__code__
watch = events.PY_START | events.LINE
got = []


def tracer(frame, event, arg):
    if frame.f_code is code:
        got.append((event, frame.f_lineno))
    return tracer


def hook():
    frame = sys._getframe(1)
    frame.f_trace = tracer
    frame.f_trace_opcodes = True
    sys.settrace(tracer)


mon.use_tool_id(3, "watch")
for event in (events.PY_START, events.LINE):
    mon.register_callback(3, event, lambda *args: None)
if sys.argv[1] != "alone":
    mon.set_local_events(3, code, watch)
if sys.argv[1] == "prepared":
    mon.use_tool_id(4, "second")
    mon.set_local_events(4, code, watch | events.INSTRUCTION)
    mon.set_local_events(4, code, 0)
    mon.free_tool_id(4)
sys.breakpointhook = hook
test_middle.test_one()
sys.settrace(None)
print(sys.version.split()[0], sys.argv[1], "first event:", *got[0])
```

```text
$ for how in alone watched prepared; do python cause.py "$how"; done   # on each of three Pythons
3.13.13 alone first event: opcode 3
3.13.13 watched first event: line 4
3.13.13 prepared first event: opcode 3
3.14.4 alone first event: opcode 3
3.14.4 watched first event: line 4
3.14.4 prepared first event: opcode 3
3.14.10 alone first event: opcode 3
3.14.10 watched first event: line 4
3.14.10 prepared first event: opcode 3
```

</details>

### The change

[`arm`, L620-L641](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/paths.rs#L620-L641), sets the events of purba's tool on each function of the module, once at the load. From 3.13 on, it now also takes a free tool ID there. For each function, it sets purba's events and `INSTRUCTION` for that ID, and then none. Python makes the table at this moment, and keeps it. `arm` then frees the ID, before a test runs.

<details><summary>The diff of the trial</summary>

```diff
diff --git a/crates/execution/src/paths.rs b/crates/execution/src/paths.rs
index caad2f94..0bb0fe37 100644
--- a/crates/execution/src/paths.rs
+++ b/crates/execution/src/paths.rs
@@ -623,6 +623,18 @@ fn arm(code: &Bound<'_, PyAny>) -> PyResult<bool> {
         return Ok(false);
     };
     let setter = setter(py)?;
+    // From 3.13 on, `pdb` asks for each opcode of a function, then starts to
+    // trace it. Python forgets the request if that gives an event its second
+    // tool, and `pdb` stops one line late. It forgets nothing in a function that
+    // had two tools, one with `INSTRUCTION`, before:
+    // https://github.com/python/cpython/issues/157900
+    let monitoring = py.import("sys")?.getattr("monitoring")?;
+    let instruction: u32 = monitoring
+        .getattr("events")?
+        .getattr("INSTRUCTION")?
+        .extract()?;
+    let take = |id: &u8| monitoring.call_method1("use_tool_id", (id, "purba"));
+    let second = (0..6).find(|id| py.version_info() >= (3, 13) && take(id).is_ok());
     let code_type = code.get_type();
     let mut waiting: Vec<Bound<'_, PyAny>> = Vec::new();
     for constant in code.getattr("co_consts")?.try_iter()? {
@@ -633,10 +645,17 @@ fn arm(code: &Bound<'_, PyAny>) -> PyResult<bool> {
             continue;
         }
         setter.call1((tool.id, &current, tool.events))?;
+        if let Some(second) = second {
+            setter.call1((second, &current, tool.events | instruction))?;
+            setter.call1((second, &current, 0))?;
+        }
         for constant in current.getattr("co_consts")?.try_iter()? {
             waiting.push(constant?);
         }
     }
+    if let Some(second) = second {
+        monitoring.call_method1("free_tool_id", (second,))?;
+    }
     Ok(true)
 }
 
```

</details>

### Today and after

On Linux, with CPython 3.12.15, 3.13.13, 3.14.4 and 3.14.10t, on wheels of `c565c0bb` with and without the diff. Each cell is the line of the first stop. The call stands on the line in the second column.

| the test | the call | 3.12, both wheels | 3.13 `main` | 3.13 after | 3.14 and 3.14t `main` | 3.14 and 3.14t after |
|---|---|---|---|---|---|---|
| `test_middle.py` of this issue | 3 | 4 | **4** | 3 | 3 | 3 |
| `breakpoint()` in a `for` of three turns | 5 | 6 | **6** | 5 | 5 | 5 |
| `breakpoint()` in a generator under `contextmanager` | 8 | 9 | **9** | 8 | 8 | 8 |
| `pdb.Pdb().set_trace()` | 6 | 7 | **7** | 6 | **7** | 6 |

With the diff, all 646 tests of `tests/*.bats` pass on each of the four, and so do the 757 Rust tests on 3.12. `cargo clippy --all-targets` is clean.

A module of 3,000 functions and one test takes this long, as the median of 10 runs of each wheel in turn:

| | `main` | after |
|---|---|---|
| 3.13.13 | 118 ms | 116 ms |
| 3.14.4 | 137 ms | 142 ms |

### What else was weighed

- **purba's own tool asks for each opcode, and turns each one off as it comes.** It is shorter, and it mends 3.13 and 3.14. But on 3.14.4 and on 3.14.10t, 9 tests of the wheel then fail. In `tests/rules.bats`, `test_branch` passes where purba must refuse it: `[second-path] line 21 went one way only`. Nobody found out why.
- **Wait for CPython.** 3.13 then stays wrong for good.

### The record

[A debugger stops only in the tester's code, and in the process of the case](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md?plain=1) names no line of a stop. The words below are a draft for the person.

Its Decision Outcome gets one bullet after [L54](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md?plain=1#L54):

> - **The first stop of a debugger in a test is at the same line as with no purba.** From 3.13 on, that is the line of the `breakpoint()`. purba's watch makes CPython forget that `pdb` asked for each opcode. So purba holds a second tool ID of `sys.monitoring` for a moment as it loads a module, which makes CPython keep the request.

Its Downside list gets one bullet after [L76](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md?plain=1#L76):

> - **The first stop can still be one line late if other tools hold each other tool ID as the module loads.** purba then finds no second one.

Its Confirmation gets one sentence for each of the two tests. Its table of facts gets a row for the cause and one for the lines of the stops, which cite this comment.

### The tests

Both are in `tests/debugger.bats`.

| test | on `main` | after |
|---|---|---|
| `n` of `pdb` goes from line to line of the test, across an expectation. [L172](https://github.com/kalonji-tools/purba/blob/c565c0bb/tests/debugger.bats#L172) took a late first stop as right on each version. It now does so before 3.13 only | fails on 3.13 | passes on all four |
| new: a `Pdb` of the test's own stops at the line of its call | fails on 3.13, 3.14 and 3.14t | passes on all four |

<details><summary>The diff of the tests</summary>

```diff
diff --git a/tests/debugger.bats b/tests/debugger.bats
index 74e17f4a..26e244ae 100644
--- a/tests/debugger.bats
+++ b/tests/debugger.bats
@@ -161,6 +161,13 @@ test_seen.py __str__ in the case
 SEEN
 }
 
+# Whether pdb of this Python stops at the line of the call that starts it.
+own_line() {
+  local purba
+  purba=$(command -v purba)
+  "${purba%/*}/python" -c 'import sys; sys.exit(sys.version_info < (3, 13))'
+}
+
 @test "n of pdb goes from line to line of the test, across an expectation" {
   unset PYTHONBREAKPOINT
   run -0 --separate-stderr purba test_pdb.py <<<$'n\nn\nn\nc'
@@ -169,7 +176,9 @@ SEEN
   stops=$(grep -oE '[^/ ]+\([0-9]+\)[a-z_]+\(\)' <<<"${output}")
   # Before 3.13, `breakpoint()` stops at the line after its own:
   # https://docs.python.org/3.14/library/pdb.html#pdb.set_trace
-  [[ "${stops}" == 'test_pdb.py(2)'* ]] || stops=$'test_pdb.py(2)test_pdb()\n'"${stops%$'\n'*}"
+  if ! own_line; then
+    stops=$'test_pdb.py(2)test_pdb()\n'"${stops%$'\n'*}"
+  fi
   diff -u - <(printf '%s\n' "${stops}") <<'STOPS'
 test_pdb.py(2)test_pdb()
 test_pdb.py(3)test_pdb()
@@ -178,6 +187,15 @@ test_pdb.py(5)test_pdb()
 STOPS
 }
 
+@test "a Pdb of the test's own stops at the line of its call" {
+  unset PYTHONBREAKPOINT
+  run -0 --separate-stderr purba test_own_pdb.py <<<'c'
+
+  local line=7
+  if own_line; then line=6; fi
+  [[ "${output}" == *"test_own_pdb.py(${line})test_own_pdb()"* ]] || false
+}
+
 @test "breakpoint() stops once, though a replay runs the test for each later expectation" {
   run -0 --separate-stderr purba test_replay.py
 
diff --git a/tests/debugger/test_own_pdb.py b/tests/debugger/test_own_pdb.py
new file mode 100644
index 00000000..f3ba6414
--- /dev/null
+++ b/tests/debugger/test_own_pdb.py
@@ -0,0 +1,8 @@
+import pdb
+
+
+def test_own_pdb() -> None:
+    n = 41
+    pdb.Pdb().set_trace()
+    n += 1
+    assert n == 42
```

</details>

### Your answer

2026-12-28: "agree", to the preparation at the load, with `pdb.Pdb()` on 3.14 as part of it.

### Disclosures

- **The debuggers `ipdb` and `pudb` were not run.** `pdb.Pdb()` stands for a debugger that uses `sys.settrace`.
- **macOS was not run,** and no CPython with the fix was.
- **The new code stays until each Python that purba supports has CPython's fix.** 3.13 never gets it.
- **[Execution watches with one of the tool IDs 3 and 4, L142](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L142), stays true.** The second ID is free again before a test runs, so that record does not change.
