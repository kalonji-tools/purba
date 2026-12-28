## Probe: purba takes as its own an interrupt that stopped the run

The parent masks SIGINT. A fork that reads one expectation alone unmasks it, takes the SIGINT, and catches it. Each run is on Linux with CPython 3.13.13, one process group and one case at once. Each case ran 3 times, and the 3 runs gave the same lines.

**Without this rule, purba exits 0 with a test that never ran.** The wheel is the one of [the second probe](https://github.com/kalonji-tools/purba/pull/1892#issuecomment-8139098881):

```text
SIGINT to the fork's pid alone; purba ended 0; test_two ran: False
test_x.py::test_one passed
2 cases: 1 passed, 1 unreached

```

The wheel of `0d82d108` alone gives the same lines. `main`, on the wheel of `fbb241cc`, runs the later test:

```text
SIGINT to the fork's pid alone; purba ended 0; test_two ran: True
test_x.py::test_one passed
test_x.py::test_two passed
2 cases: 2 passed

```

**With the rule, purba dies by SIGINT.** The person agreed to it on 2026-12-28: when an interrupt stopped the run, purba takes it as its own, even if no process passed it on. The wheel is `0d82d108` with the patch below, which also holds the rule of the second probe:

```text
SIGINT to the fork's pid alone; purba ended -2; test_two ran: False
test_x.py::test_one passed
purba: interrupt: SIGINT; a second interrupt exits at once
2 cases: 1 passed, 1 unreached

```

With a second module, `test_y.py`, which holds one test, no test of that module starts:

```text
SIGINT to the fork's pid alone; purba ended -2; test_two ran: False
test_x.py::test_one passed
purba: interrupt: SIGINT; a second interrupt exits at once
3 cases: 1 passed, 2 unreached

```

Without the rule, the same two modules give:

```text
SIGINT to the fork's pid alone; purba ended 0; test_two ran: False
test_x.py::test_one passed
3 cases: 1 passed, 2 unreached

```

**[Case 4 of the first probe](https://github.com/kalonji-tools/purba/pull/1892#issuecomment-8138789176) now dies by SIGINT too.** Without the rule, purba exits 4 there:

```text
SIGINT to the fork's pid alone; purba ended -2; test_two ran: False
test_x.py::test_one project error: [readings-differ] assert slow() is True holds after the expectations before it, and raises when read alone
purba: interrupt: SIGINT; a second interrupt exits at once
2 cases: 1 blocked, 1 unreached; 1 project error

```

Cases 1, 2, 3 and 5 of the first probe give the lines that they gave without this rule, in 3 runs each. Six scenarios of `probe.py` of `proto/1807-interrupt-each-case` give these lines with one process group:

```text
## ctrl-c
  one group: 3.58-3.6 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_child interrupted
      test_deaf passed
      test_fourth interrupted
      5 cases: 1 passed, 3 interrupted, 1 unreached
## sigterm to purba
  one group: 0.26-0.27 s after the last key
    5x -15; left ['sleep']; announced 1x
      test_plain interrupted
      test_child interrupted
      test_deaf interrupted
      test_fourth interrupted
      5 cases: 4 interrupted, 1 unreached
## a test interrupts itself
  one group: 0.55-0.56 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_self interrupted
      test_third interrupted
      test_fourth interrupted
      5 cases: 4 interrupted, 1 unreached
## ctrl-c, a slow reader
  one group: 0.01-0.02 s after the last key
    5x -2; left none; announced 1x
      test_reads interrupted
      test_beside interrupted
      2 cases: 2 interrupted
## ctrl-c twice
  one group: 0.0-0.0 s after the last key
    5x -2; left none; announced 1x
      test_plain interrupted
      test_child interrupted
## ctrl-c between the look and the fork
  one group: 0.55-0.57 s after the last key
    5x -2; left none; announced 1x
      test_00 interrupted
      test_01 interrupted
      test_02 interrupted
      12 cases: 3 interrupted, 9 unreached
```

Not run: macOS, and more than one case at once in the case of the fork.

### The test and the command

`python -I lone.py <purba> <folder> one 1` ran each case of the fork, with `none` in place of `one` on `main`. `lone.py` is in the first probe. For two modules, it ran `purba` with no query.

```python
import os, signal, time
from pathlib import Path
TEST = []
def slow():
    if os.getpid() != TEST[0]:
        signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})
        Path("marker").write_text(str(os.getpid()))
        try:
            time.sleep(3)
        except KeyboardInterrupt:
            pass
    return True
def test_one():
    TEST.append(os.getpid())
    assert 1 == 1
    assert slow() is True
def test_two():
    Path("two").touch()
    assert 2 == 2
```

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
 
diff --git a/crates/execution/src/zygote.rs b/crates/execution/src/zygote.rs
index 51fd81de..ccc4105d 100644
--- a/crates/execution/src/zygote.rs
+++ b/crates/execution/src/zygote.rs
@@ -794,6 +794,8 @@ impl Zygote {
         let status = wait(self.pid).unwrap_or(0);
         self.reaped = Some(status);
         interrupt::follow_zygote(0);
+        // An interrupt that no process handed on still stopped the run.
+        interrupt::adopt(crate::death::stopped());
         crate::death::reaped(); // PROTOTYPE (#1874)
         status
     }
```
