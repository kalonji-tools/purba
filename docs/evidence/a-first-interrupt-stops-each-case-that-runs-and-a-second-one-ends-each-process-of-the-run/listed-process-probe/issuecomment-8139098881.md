## Probe: a child that C code forked signals nobody

The person agreed to one more rule on 2026-12-28: a process other than purba that is not on the run's shared list signals nobody. This probe runs it. The wheel is `0d82d108` with the patch below, on Linux with CPython 3.13.13. It uses one process group, unless a line names the other design.

**A test that sends SIGTERM to a child that C code forked no longer stops the run.** The test and the command are those of [case 5 of the first probe](https://github.com/kalonji-tools/purba/pull/1892#issuecomment-8138789176). Each of 3 runs gave these lines, which are the lines of `main` there:

```text
ended 4 at 0.41 s
test_x.py::test_one project error: [second-path] line 5 went one way only, and the lines before the first expectation take one path; [second-path] line 6 did not run, and the lines before the first expectation take one path; [second-path] line 7 did not run, and the lines before the first expectation take one path
    ⚠ line 7 reads the private name _exit
test_x.py::test_two passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q

```

The project error comes from the test's own `if`, and `main` gives it too.

**Cases 1 to 4 of the first probe give the lines that they gave without the rule**, in 3 runs each.

**A SIGTERM to purba alone still stops each case.** purba is not on the list, and the rule names it as the exception. `probe.py` of `proto/1807-interrupt-each-case` ran five of its scenarios:

```text
## ctrl-c
  one group: 3.58-3.59 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_child interrupted
      test_deaf passed
      test_fourth interrupted
      5 cases: 1 passed, 3 interrupted, 1 unreached
  a group per case: 3.58-3.6 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_child interrupted
      test_deaf passed
      test_fourth interrupted
      test_later project error: the module's process exited 0
      5 cases: 1 passed, 3 interrupted, 1 blocked; 1 project error
## sigterm to purba
  one group: 0.26-0.27 s after the last key
    4x -15; left ['sleep']; announced 1x
      test_plain interrupted
      test_child interrupted
      test_deaf interrupted
      test_fourth interrupted
      5 cases: 4 interrupted, 1 unreached
    1x -15; left ['sleep']; announced 1x
      test_plain interrupted
      <python>/cpython-3.13.13-linux-x86_64-gnu/lib/python3.13/subprocess.py:1140: ResourceWarning: subprocess 1559267 is still running
        _warn("subprocess %s is still running" % self.pid,
      ResourceWarning: Enable tracemalloc to get the object allocation traceback
      test_child interrupted
      test_deaf interrupted
      test_fourth interrupted
      5 cases: 4 interrupted, 1 unreached
  a group per case: 0.01-0.03 s after the last key
    5x -15; left none; announced 1x
      test_plain interrupted
      test_child interrupted
      test_deaf interrupted
      test_fourth interrupted
      test_later project error: the module's process exited 0
      5 cases: 4 interrupted, 1 blocked; 1 project error
## a test interrupts itself
  one group: 0.56-0.57 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_self interrupted
      test_third interrupted
      test_fourth interrupted
      5 cases: 4 interrupted, 1 unreached
  a group per case: 4.05-4.06 s after the last key
    5x -2; left none; announced 1x
      test_plain passed
      test_self interrupted
      test_third passed
      test_fourth passed
      test_later passed
      5 cases: 4 passed, 1 interrupted
## ctrl-c, a slow reader
  one group: 0.01-0.02 s after the last key
    5x -2; left none; announced 1x
      test_reads interrupted
      test_beside interrupted
      2 cases: 2 interrupted
  a group per case: no end
    5x still runs after 8 s; left ['purba', 'purba', 'purba', 'purba']; announced 1x
## ctrl-c twice
  one group: 0.0-0.0 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_child interrupted
  a group per case: 0.0-0.0 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_child interrupted
```

Not run: macOS, and an interrupt that reaches a case before the case puts its pid on the list.

### The patch

```diff
diff --git a/crates/execution/src/death.rs b/crates/execution/src/death.rs
index 2d7e5e2d..547663be 100644
--- a/crates/execution/src/death.rs
+++ b/crates/execution/src/death.rs
@@ -71,6 +71,16 @@ pub fn first(signum: i32) -> bool {
     let Some(page) = page().filter(|_| one()) else {
         return false;
     };
+    // A child that C code forked keeps this handler, and is on no list. purba is
+    // on no list either, and still signals the others.
+    let own = crate::fork::pid();
+    if !crate::interrupt::is_purba()
+        && std::iter::once(&page.zygote)
+            .chain(&page.cases)
+            .all(|slot| slot.load(SeqCst) != own)
+    {
+        return true;
+    }
     if page
         .stage
         .compare_exchange(0, signum, SeqCst, SeqCst)
diff --git a/crates/execution/src/interrupt.rs b/crates/execution/src/interrupt.rs
index 332c7d12..64394dad 100644
--- a/crates/execution/src/interrupt.rs
+++ b/crates/execution/src/interrupt.rs
@@ -301,7 +301,7 @@ extern "C" fn native_handler(signum: libc::c_int) {
 }
 
 /// Whether this process is purba, and not a zygote or a test's process.
-fn is_purba() -> bool {
+pub(crate) fn is_purba() -> bool {
     PURBA.load(Ordering::SeqCst) == crate::fork::pid()
 }
 
```
