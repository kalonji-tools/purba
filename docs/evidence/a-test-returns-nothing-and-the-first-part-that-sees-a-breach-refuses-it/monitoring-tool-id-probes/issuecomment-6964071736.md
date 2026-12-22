## Probe 2: the cost of reading the events at each step

> [The corrections](https://github.com/kalonji-tools/purba/issues/1084#issuecomment-6964498987), items 4 to 6: `crates/selection` differs from `8d3e66d1` by a test module; each median is of five runs of 10 cases; that the cost grows with the statements is unmeasured.

Three wheels on CPython 3.12.14, on one Linux machine:

- **main:** the wheel of `main` at `75df252c`. `crates/` does not differ from `main` at `8d3e66d1`, the base of [the pull request](https://github.com/kalonji-tools/purba/pull/1085).
- **scan:** `main` at `8d3e66d1` with the change of `scan.diff` below, a commit that was never pushed. After each statement before the first expectation, it reads the events of tool 3 or 4 on each code object of the test module, and sets them again where they differ. It also reads them once as each case starts.
- **case:** **scan** with the one line of `case.diff`: it reads the events only as each case starts.

`cost.sh` runs each module with **main** and then with the other wheel, five rounds. `test_calls_on.py` is the module of [probe 3 of #1082](https://github.com/kalonji-tools/purba/issues/1082#issuecomment-6963072388): 10 tests, each of whose act makes 20,000 calls of `add`. `test_calls_wide.py` adds 200 functions that no test calls. Each run passed its 10 cases.

- **Reading the events at each step costs about 25 ms a case on `test_calls_on.py`, and about 320 ms a case on `test_calls_wide.py`.** Medians of 10 cases: 377 ms on **main** and 631 ms on **scan** for `test_calls_on.py`; 396 ms and 3,598 ms for `test_calls_wide.py`. The cost grows with the statements that a case runs before its first expectation, times the functions of the module.
- **Reading them once a case costs nothing that this probe can tell from the noise.** Medians: 395 ms on **main** and 377 ms on **case** for `test_calls_on.py`; 397 ms and 397 ms for `test_calls_wide.py`.
- **`sys.monitoring.set_local_events` takes another value by assignment, on CPython 3.12.14 and 3.14.4.** `wrap_check.py` replaces it with a function that counts its calls, and a call through the name and a call through a name bound after the replacement each reach that function.

<details><summary><code>cost.sh</code></summary>

```bash
#!/usr/bin/env bash
# cost.sh <main purba> <branch purba> <rounds> <module...>: runs each module with
# the purba of main, then with the purba of the branch, once each per round, and
# prints the ms of each run, its exit code and its last line.
A=$1
B=$2
N=$3
shift 3
for r in $(seq 1 "$N"); do
  for f in "$@"; do
    for P in "$A" "$B"; do
      name=main
      [ "$P" = "$B" ] && name=branch
      s=$(date +%s%N)
      "$P" "$f" >last.txt 2>&1
      rc=$?
      e=$(date +%s%N)
      echo "$name $f $(((e - s) / 1000000)) rc=$rc $(tail -1 last.txt)"
    done
  done
done
```

</details>

<details><summary><code>test_calls_wide.py</code>, how it is made</summary>

```bash
{ printf 'import sys\n\n\ndef add(a, b):\n    return a + b\n'
  for i in $(seq 1 200); do printf '\n\ndef spare%d(a):\n    return a\n' $i; done
  for i in $(seq 1 10); do printf '\n\ndef test_c%d():\n    total = 0\n    for i in range(20000):\n        total = add(total, 1)\n    assert total == 20000\n' $i; done
} > test_calls_wide.py
```

`test_calls_on.py` is the same, without the 200 functions.

</details>

<details><summary><code>scan.diff</code>, against <code>8d3e66d1</code> with the tests of <code>9886b4cd</code></summary>

```diff
diff --git a/crates/assertion/src/lib.rs b/crates/assertion/src/lib.rs
index 1da779c6..5489360e 100644
--- a/crates/assertion/src/lib.rs
+++ b/crates/assertion/src/lib.rs
@@ -1115,11 +1115,13 @@ pub trait Readers: Sync {
 }
 
 /// What a case or a module replaced that a test keeps: the first hook of the
-/// process that it replaced, by its name, or the warning filters.
+/// process that it replaced, by its name, the warning filters, or the events
+/// that the watch of the paths set.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum Replaced {
     Hook(&'static str),
     Filters,
+    Events,
 }
 
 impl Replaced {
@@ -1129,6 +1131,7 @@ impl Replaced {
         match self {
             Self::Hook(name) => name,
             Self::Filters => "the warning filters",
+            Self::Events => "the events of sys.monitoring that purba watches with",
         }
     }
 
@@ -1136,7 +1139,7 @@ impl Replaced {
     #[must_use]
     pub const fn rule(self) -> &'static str {
         match self {
-            Self::Hook(_) => "a test keeps purba's hooks",
+            Self::Hook(_) | Self::Events => "a test keeps purba's hooks",
             Self::Filters => "a test keeps the filters that the run began with",
         }
     }
diff --git a/crates/execution/src/lib.rs b/crates/execution/src/lib.rs
index cd007e6b..4597ebc1 100644
--- a/crates/execution/src/lib.rs
+++ b/crates/execution/src/lib.rs
@@ -317,6 +317,12 @@ impl<'py, T: Clone> Worker<'py, T> {
         let py = self.py;
         let (own, interrupted) = if window.landed() {
             (Ok(None), true)
+        } else if let Some((third, fourth)) = paths::held(py) {
+            let own = Err(Error::project(format!(
+                "sys.monitoring holds the tool ids 3 and 4 for {third} and {fourth}, \
+                 and execution watches with one of them"
+            )));
+            (own, false)
         } else {
             thread::hold_filters(py);
             let (loaded, landed) = interrupt::calling(py, || {
@@ -330,7 +336,13 @@ impl<'py, T: Clone> Worker<'py, T> {
                         replaced.rule()
                     )));
                 }
-                paths::arm(loaded.code()).map_err(|err| error(&err))?;
+                if !paths::arm(loaded.code()).map_err(|err| error(&err))? {
+                    return Err(Error::project(
+                        "[hook-replaced] the module took the tool ids 3 and 4 of \
+                         sys.monitoring as it loaded, and a test keeps purba's hooks"
+                            .to_owned(),
+                    ));
+                }
                 Ok(Some(loaded))
             });
             (own, landed)
diff --git a/crates/execution/src/paths.rs b/crates/execution/src/paths.rs
index 2814bfb6..638c59c4 100644
--- a/crates/execution/src/paths.rs
+++ b/crates/execution/src/paths.rs
@@ -474,12 +474,31 @@ fn tool(py: Python<'_>) -> Option<&Tool> {
     .as_ref()
 }
 
+/// Each code object on which [`arm`] set the events of the watch.
+static ARMED: Mutex<Vec<Py<PyAny>>> = Mutex::new(Vec::new());
+
+/// The names under which other tools hold both tool ids that the watch can
+/// take, before purba took one. Gives `None` when one is free, or when purba
+/// holds one.
+pub fn held(py: Python<'_>) -> Option<(String, String)> {
+    if TOOL.get(py).is_some() {
+        return None;
+    }
+    let monitoring = py.import("sys").ok()?.getattr("monitoring").ok()?;
+    let holder = |id: u8| -> Option<String> {
+        let name = monitoring.call_method1("get_tool", (id,)).ok()?;
+        (!name.is_none()).then(|| name.to_string())
+    };
+    Some((holder(3)?, holder(4)?))
+}
+
 /// Sets the events of the watch on each code object inside `code`, the code of
-/// a module, at any depth. The module's own code stays unwatched.
-pub fn arm(code: &Bound<'_, PyAny>) -> PyResult<()> {
+/// a module, at any depth. The module's own code stays unwatched. Gives
+/// `false` when every tool id that the watch can take is taken.
+pub fn arm(code: &Bound<'_, PyAny>) -> PyResult<bool> {
     let py = code.py();
     let Some(tool) = tool(py) else {
-        return Ok(());
+        return Ok(false);
     };
     let monitoring = py.import("sys")?.getattr("monitoring")?;
     let code_type = code.get_type();
@@ -487,6 +506,7 @@ pub fn arm(code: &Bound<'_, PyAny>) -> PyResult<()> {
     for constant in code.getattr("co_consts")?.try_iter()? {
         waiting.push(constant?);
     }
+    let mut armed = Vec::new();
     while let Some(current) = waiting.pop() {
         if !current.is_instance(&code_type)? {
             continue;
@@ -495,8 +515,36 @@ pub fn arm(code: &Bound<'_, PyAny>) -> PyResult<()> {
         for constant in current.getattr("co_consts")?.try_iter()? {
             waiting.push(constant?);
         }
+        armed.push(current.unbind());
     }
-    Ok(())
+    ARMED
+        .lock()
+        .unwrap_or_else(PoisonError::into_inner)
+        .extend(armed);
+    Ok(true)
+}
+
+/// Whether the events of a code object that [`arm`] set differ from those it
+/// set. It sets them again on each that differs.
+pub fn events_changed(py: Python<'_>) -> bool {
+    let Some(tool) = TOOL.get(py).and_then(Option::as_ref) else {
+        return false;
+    };
+    let Ok(monitoring) = py.import("sys").and_then(|sys| sys.getattr("monitoring")) else {
+        return false;
+    };
+    let mut changed = false;
+    for code in ARMED.lock().unwrap_or_else(PoisonError::into_inner).iter() {
+        let events = monitoring
+            .call_method1("get_local_events", (tool.id, code))
+            .and_then(|events| events.extract::<u32>());
+        if events.is_ok_and(|events| events == tool.events) {
+            continue;
+        }
+        changed = true;
+        drop(monitoring.call_method1("set_local_events", (tool.id, code, tool.events)));
+    }
+    changed
 }
 
 /// Starts the watch of a case on this thread, whose test runs `test`, and
@@ -505,6 +553,9 @@ pub fn start(py: Python<'_>, test: &Bound<'_, PyAny>, before: usize) {
     if tool(py).is_none() {
         return;
     }
+    // Each case starts with the events that `arm` set, though an earlier case
+    // changed them after its first expectation, where no step looks.
+    events_changed(py);
     // Each case sees each event again, though an earlier case disabled it.
     drop(
         py.import("sys")
diff --git a/crates/execution/src/thread.rs b/crates/execution/src/thread.rs
index 61ccdb94..7503defa 100644
--- a/crates/execution/src/thread.rs
+++ b/crates/execution/src/thread.rs
@@ -157,12 +157,15 @@ pub fn hook(py: Python<'_>) -> PyResult<&'static Py<Hook>> {
 /// Names what the process replaced since the filters were last held: the first
 /// place of `threading.excepthook` and `sys.unraisablehook` that holds anything
 /// but the hook, which [`hooks_replaced`] puts back, or else the warning
-/// filters, when they differ from those held, or hold them in another order.
-/// Gives `None` when neither changed.
+/// filters, when they differ from those held, or hold them in another order,
+/// or else the events of the watch of the paths, which it sets again. Gives
+/// `None` when none changed.
 pub fn replaced(py: Python<'_>) -> Option<Replaced> {
+    let events = crate::paths::events_changed(py);
     hooks_replaced(py)
         .map(Replaced::Hook)
         .or_else(|| filters_differ(py).then_some(Replaced::Filters))
+        .or_else(|| events.then_some(Replaced::Events))
 }
 
 /// The warning filters that a case or a load began with: a copy of
```

</details>

<details><summary><code>case.diff</code>, against <strong>scan</strong></summary>

```diff
diff --git a/crates/execution/src/thread.rs b/crates/execution/src/thread.rs
index 7503defa..915554e2 100644
--- a/crates/execution/src/thread.rs
+++ b/crates/execution/src/thread.rs
@@ -161,7 +161,7 @@ pub fn hook(py: Python<'_>) -> PyResult<&'static Py<Hook>> {
 /// or else the events of the watch of the paths, which it sets again. Gives
 /// `None` when none changed.
 pub fn replaced(py: Python<'_>) -> Option<Replaced> {
-    let events = crate::paths::events_changed(py);
+    let events = false;
     hooks_replaced(py)
         .map(Replaced::Hook)
         .or_else(|| filters_differ(py).then_some(Replaced::Filters))
```

</details>

<details><summary><code>wrap_check.py</code></summary>

```python
import sys
m = sys.monitoring
seen = []
orig = m.set_local_events
def wrapped(tool, code, events):
    seen.append((tool, events))
    return orig(tool, code, events)
try:
    m.set_local_events = wrapped
    ok = "assigned"
except Exception as e:
    ok = repr(e)
imported = sys.monitoring.set_local_events
import importlib
def f(): pass
m.use_tool_id(3, "x")
imported(3, f.__code__, 0)
sys.monitoring.set_local_events(3, f.__code__, 0)
print(sys.version.split()[0], ok, "calls seen:", len(seen), "type:", type(m).__name__)
```

</details>

<details><summary>output of <code>cost.sh main scan 5 test_calls_on.py test_calls_wide.py</code></summary>

```text
main test_calls_on.py 371 rc=0 10 cases: 10 passed
scan test_calls_on.py 639 rc=0 10 cases: 10 passed
main test_calls_wide.py 390 rc=0 10 cases: 10 passed
scan test_calls_wide.py 3598 rc=0 10 cases: 10 passed
main test_calls_on.py 377 rc=0 10 cases: 10 passed
scan test_calls_on.py 628 rc=0 10 cases: 10 passed
main test_calls_wide.py 393 rc=0 10 cases: 10 passed
scan test_calls_wide.py 3625 rc=0 10 cases: 10 passed
main test_calls_on.py 369 rc=0 10 cases: 10 passed
scan test_calls_on.py 631 rc=0 10 cases: 10 passed
main test_calls_wide.py 396 rc=0 10 cases: 10 passed
scan test_calls_wide.py 3516 rc=0 10 cases: 10 passed
main test_calls_on.py 419 rc=0 10 cases: 10 passed
scan test_calls_on.py 635 rc=0 10 cases: 10 passed
main test_calls_wide.py 400 rc=0 10 cases: 10 passed
scan test_calls_wide.py 3713 rc=0 10 cases: 10 passed
main test_calls_on.py 411 rc=0 10 cases: 10 passed
scan test_calls_on.py 621 rc=0 10 cases: 10 passed
main test_calls_wide.py 402 rc=0 10 cases: 10 passed
scan test_calls_wide.py 3570 rc=0 10 cases: 10 passed
```

</details>

<details><summary>output of <code>cost.sh main case 5 test_calls_on.py test_calls_wide.py</code></summary>

```text
main test_calls_on.py 400 rc=0 10 cases: 10 passed
case test_calls_on.py 375 rc=0 10 cases: 10 passed
main test_calls_wide.py 406 rc=0 10 cases: 10 passed
case test_calls_wide.py 398 rc=0 10 cases: 10 passed
main test_calls_on.py 395 rc=0 10 cases: 10 passed
case test_calls_on.py 374 rc=0 10 cases: 10 passed
main test_calls_wide.py 392 rc=0 10 cases: 10 passed
case test_calls_wide.py 393 rc=0 10 cases: 10 passed
main test_calls_on.py 422 rc=0 10 cases: 10 passed
case test_calls_on.py 401 rc=0 10 cases: 10 passed
main test_calls_wide.py 397 rc=0 10 cases: 10 passed
case test_calls_wide.py 397 rc=0 10 cases: 10 passed
main test_calls_on.py 388 rc=0 10 cases: 10 passed
case test_calls_on.py 384 rc=0 10 cases: 10 passed
main test_calls_wide.py 386 rc=0 10 cases: 10 passed
case test_calls_wide.py 388 rc=0 10 cases: 10 passed
main test_calls_on.py 386 rc=0 10 cases: 10 passed
case test_calls_on.py 377 rc=0 10 cases: 10 passed
main test_calls_wide.py 401 rc=0 10 cases: 10 passed
case test_calls_wide.py 397 rc=0 10 cases: 10 passed
```

</details>

<details><summary>output of <code>wrap_check.py</code></summary>

```text
3.12.14 assigned calls seen: 2 type: module
3.14.4 assigned calls seen: 2 type: module
```

</details>

Commands: `bash cost.sh <main venv>/bin/purba <venv>/bin/purba 5 test_calls_on.py test_calls_wide.py`, and `<venv>/bin/python wrap_check.py`, in the folder of the modules. `cost.sh` names the second wheel `branch`; the output above names it by its build.

Assisted-by: Claude:claude-opus-5-5

