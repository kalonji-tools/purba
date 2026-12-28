## Spec, read against `main` at `8126b019`

A breakpoint that an editor sets stops in a module's code and in each test. The debugger follows purba into the zygote and into each test's process.

### The two causes

```
              purba ───fork──▶ zygote ───fork──▶ test's process
                                 │                  │
                            module code         ● breakpoint
 main     debugger on          lost              lost, and the run hangs
 after    debugger on          on                on, and it stops
```

1. **The debugger never attaches to the child.** debugpy [puts its own function in the place of `os.fork`, L1735](https://github.com/microsoft/debugpy/blob/v1.8.23/src/debugpy/_vendored/pydevd/_pydev_bundle/pydev_monkey.py#L1735), and [that function attaches in the child, L1665-L1670](https://github.com/microsoft/debugpy/blob/v1.8.23/src/debugpy/_vendored/pydevd/_pydev_bundle/pydev_monkey.py#L1665-L1670). purba calls [`libc::fork`, L41](https://github.com/kalonji-tools/purba/blob/8126b019/crates/execution/src/fork.rs#L41).
2. **purba holds the GIL while it waits for another process.** The body of this issue does not name this one. The threads of the debugger then cannot run. purba waits so for [the next test, L98](https://github.com/kalonji-tools/purba/blob/8126b019/crates/execution/src/forked.rs#L98), for [the test's process, L128](https://github.com/kalonji-tools/purba/blob/8126b019/crates/execution/src/forked.rs#L128), for [the load, L191](https://github.com/kalonji-tools/purba/blob/8126b019/crates/execution/src/zygote.rs#L191) and [again when a module loads twice, L204](https://github.com/kalonji-tools/purba/blob/8126b019/crates/execution/src/zygote.rs#L204), and for [the case, L190](https://github.com/kalonji-tools/purba/blob/8126b019/crates/execution/src/hand.rs#L190).

With the first cause mended alone, 5 of 24 runs hung after a stop in a module's code, on CPython 3.12.15 and 3.13.13. In one hung run, the test's process waited for the debugger, and the zygote waited in `waitpid` while a debugpy thread there was in the middle of a send.

### The change

All of it is in `crates/execution/src`.

1. **purba forks the zygote and each test's process through the debugger's `os.fork`.** It does so only when `os.fork` is not `posix.fork` at purba's first fork, before purba loads a module. A fork that reads an expectation alone, and a replay, still use `libc::fork`, because [the debugger is off there, L42](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md?plain=1#L42).
2. **purba releases the GIL at the waits above, only while such a debugger is there.** A run with no debugger keeps it, as today.
3. **purba hides the `DeprecationWarning` of `os.fork` in that call.** CPython [warns when a process with threads forks](https://docs.python.org/3.14/library/os.html#os.fork). These threads are the debugger's, and the line came once for each test.

### Today and after

On Linux, with debugpy 1.8.23, on CPython 3.12.15, 3.13.13 and 3.14.4. Each row gave the same on all three.

| the run | `main` | with the change |
|---|---|---|
| the reproduction of this issue | no stop, no end | stops at line 7, `got` is 6 and `n` is 2 |
| a breakpoint in a module's own code, 12 runs on each | not run | 0 of 36 hang |
| three expectations that call a function with a breakpoint in it | not run | stops in the test's process alone |
| a test with a live thread, so purba replays it | not run | no second stop in the replay |
| the editor asks purba's own process for its threads, while a test is stopped | not run | it answers at once |

With the GIL released in the zygote alone, purba's own process answered that last question only once the test went on.

### The record

[The record of where a debugger stops](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md?plain=1) gets this. The words are a draft for the person.

In the Decision Outcome:

> - **A debugger that replaces `os.fork` before purba starts follows purba into the zygote and into each test's process.** purba forks both through the function that the debugger put there. debugpy, the debugger behind VS Code's Python debugging, works so.
> - **While purba waits for another process, the threads of such a debugger run.** It then answers its editor, and tells it of each stop.

Under Downside:

> - **An editor shows the zygote as a process of its own**, beside purba and each test's process.
> - **A debugger that follows a fork in another way does not follow purba.** Its breakpoint in a test can still hang the run.
> - **No test runs a debugger of an editor.** A stand-in that replaces `os.fork` takes its place, so a debugger that changes how it follows a fork breaks no test.

### The tests

In `tests/debugger.bats`, with a stand-in that replaces `os.fork` and starts a thread in each process that it follows. The thread starts through `_thread`, so `threading.enumerate` does not list it, as with debugpy:

| case | on `main` | after |
|---|---|---|
| a test with two expectations | the stand-in follows no process | it follows the zygote and the test's process, and no fork that reads alone; stderr is empty |
| a test that asks each thread of the stand-in for an answer | no thread answers | the threads of purba, the zygote and the test's process answer while the test runs |
| the stand-in refuses the fork of the zygote | the run goes on | a project error of the module, `purba cannot fork: …` |
| the stand-in refuses the fork of a test's process | the run goes on | a project error of the test, `purba cannot fork: …` |

The stand-in at the end of this comment gave each "after" on all three versions. On `main`, it followed no process, and no refusal reached the run.

### Your answers

2026-12-28: "agree", to both.

- **Q1. How does the debugger attach?** purba follows the debugger's own fork. The other answers were to call `os.fork` in every run, and to refuse a run under a debugger.
- **Q2. Which processes does it attach to?** The zygote and each test's process. The other answer was each test's process alone.

### Disclosures

- **VS Code itself, PyCharm, macOS and a free-threaded Python were not run.** The client speaks the protocol of an editor to debugpy.
- **The GIL cannot be released in every run.** With that, the tests of [`failed_q.rs`](https://github.com/kalonji-tools/purba/blob/8126b019/crates/command/tests/failed_q.rs) hang: they start several runs as threads of one process, and a later zygote inherits a pipe of an earlier run. The command starts one run in a process.
- **A process with threads forks, and CPython warns that this can deadlock the child.** debugpy does the same to each program that calls `os.fork`. No run of the change hung.
- **A debugger that shows its threads in `threading.enumerate` makes purba load the module again for each test**, and read each later expectation by a replay. debugpy hides its threads.
- **Anything else that replaces `os.fork` before purba starts is called too**, by the code. purba cannot tell it from a debugger.
- **The text of a refused fork names Python's exception under a debugger**: `BlockingIOError: [Errno 11] …`.
- **purba still holds the GIL as it waits for a zygote with no test left to end**, by the code. purba's own process answers no editor for that time.

### Probed

The diff below on `8126b019`: 597 of 597 bats tests of the wheel pass on CPython 3.12.15, and 80 of 80 in `debugger`, `fork`, `kinds`, `warns` and `zygote` on 3.14.4. 757 of 757 Rust tests pass, and clippy is quiet on `purba-execution`. The rest of `mise run lint` did not run.

<details><summary>The diff of the trial, and the stand-in</summary>

```diff
diff --git a/crates/execution/src/fork.rs b/crates/execution/src/fork.rs
index 7fd343d2..2b3e50fc 100644
--- a/crates/execution/src/fork.rs
+++ b/crates/execution/src/fork.rs
@@ -10,8 +10,10 @@
 use std::io::{self, ErrorKind};
 use std::sync::atomic::{AtomicBool, Ordering};
 
-use pyo3::Python;
+use pyo3::exceptions::PyDeprecationWarning;
+use pyo3::sync::PyOnceLock;
 use pyo3::types::PyAnyMethods;
+use pyo3::{Py, PyAny, PyResult, Python};
 
 /// Whether purba's own fork runs now. The child inherits it until the hooks
 /// that run after the fork return.
@@ -56,6 +58,69 @@ pub fn fork(py: Python<'_>) -> io::Result<Forked> {
     }
 }
 
+/// What a debugger put in the place of `os.fork` before purba's first fork, or
+/// `None` while `os.fork` is Python's own.
+static FOLLOWING: PyOnceLock<Option<Py<PyAny>>> = PyOnceLock::new();
+
+/// The `os.fork` of a debugger that follows each process that it forks.
+fn following(py: Python<'_>) -> Option<&'static Py<PyAny>> {
+    FOLLOWING
+        .get_or_try_init(py, || -> PyResult<_> {
+            let fork = py.import("os")?.getattr("fork")?;
+            let own = py.import("posix")?.getattr("fork")?;
+            Ok((!fork.is(&own)).then(|| fork.unbind()))
+        })
+        .ok()?
+        .as_ref()
+}
+
+/// Runs `work`, which waits for another process. The threads of a debugger that
+/// follows purba's forks run in the meantime, so that it still answers.
+pub fn waiting<R: Send>(py: Python<'_>, work: impl FnOnce() -> R + Send) -> R {
+    if following(py).is_some() {
+        py.detach(work)
+    } else {
+        work()
+    }
+}
+
+/// Forks as [`fork`] does, but through the `os.fork` of a debugger, if one
+/// follows, so that it attaches to the child.
+///
+/// # Errors
+///
+/// The operating system refused the fork.
+pub fn fork_followed(py: Python<'_>) -> io::Result<Forked> {
+    let Some(following) = following(py) else {
+        return fork(py);
+    };
+    flush(py);
+    OWN.store(true, Ordering::SeqCst);
+    let forked = quiet(py, || following.call0(py)).and_then(|pid| pid.extract::<libc::pid_t>(py));
+    OWN.store(false, Ordering::SeqCst);
+    match forked {
+        Ok(0) => Ok(Forked::Child),
+        Ok(pid) => Ok(Forked::Parent(pid)),
+        Err(error) => Err(io::Error::other(error)),
+    }
+}
+
+/// Runs `fork` with no `DeprecationWarning`. `os.fork` warns of the threads of
+/// the debugger, which are no threads of the tester:
+/// <https://docs.python.org/3.14/library/os.html#os.fork>
+fn quiet(py: Python<'_>, fork: impl FnOnce() -> PyResult<Py<PyAny>>) -> PyResult<Py<PyAny>> {
+    let warnings = py.import("warnings")?;
+    let held = warnings.call_method0("catch_warnings")?;
+    held.call_method0("__enter__")?;
+    let ignored = warnings.call_method1(
+        "simplefilter",
+        ("ignore", py.get_type::<PyDeprecationWarning>()),
+    );
+    let forked = ignored.and_then(|_| fork());
+    held.call_method1("__exit__", (py.None(), py.None(), py.None()))?;
+    forked
+}
+
 /// Whether purba's own fork runs now.
 pub fn own() -> bool {
     OWN.load(Ordering::SeqCst)
diff --git a/crates/execution/src/forked.rs b/crates/execution/src/forked.rs
index 7510249c..1493bb76 100644
--- a/crates/execution/src/forked.rs
+++ b/crates/execution/src/forked.rs
@@ -20,7 +20,7 @@ use purba_errors::{Shown, catch, panic};
 use purba_fixtures::Changed;
 
 use crate::facts::{Called, Expectation, Facts};
-use crate::fork::{Forked, flush, fork, hold, pid, restore, wait};
+use crate::fork::{Forked, flush, fork, fork_followed, hold, pid, restore, wait, waiting};
 use crate::frame::Message;
 use crate::step::{Gives, Met};
 use crate::{
@@ -95,7 +95,7 @@ fn live_as_zygote(
         module,
         loads: !load,
     };
-    while let Ok(Some(Ok(message))) = Message::read(&mut tests) {
+    while let Ok(Some(Ok(message))) = waiting(py, || Message::read(&mut tests)) {
         let (function, named, way, blocked, suppressed) = match message {
             Message::Test {
                 function,
@@ -111,7 +111,11 @@ fn live_as_zygote(
             _ => break,
         };
         let held = hold();
-        match fork(py) {
+        let forked = match way {
+            Way::Test => fork_followed(py),
+            Way::Replay(_) => fork(py),
+        };
+        match forked {
             Ok(Forked::Child) => {
                 restore(&held);
                 drop(tests);
@@ -125,7 +129,7 @@ fn live_as_zygote(
                 )
             }
             Ok(Forked::Parent(pid)) => {
-                let waited = wait(pid);
+                let waited = waiting(py, || wait(pid));
                 restore(&held);
                 match waited {
                     Ok(status) => send(&mut frames, &Message::Ended(status)),
diff --git a/crates/execution/src/hand.rs b/crates/execution/src/hand.rs
index 1840a863..5d1ba3c2 100644
--- a/crates/execution/src/hand.rs
+++ b/crates/execution/src/hand.rs
@@ -8,10 +8,13 @@ use std::fmt::Display;
 use std::ops::ControlFlow;
 use std::path::Path;
 
+use pyo3::Python;
+
 use purba_config::FromRoot;
 use purba_errors::{Error, Outcome, Suppressed};
 use purba_fixtures::Changed;
 
+use crate::fork::waiting;
 use crate::{End, Gave, Marks, Module, Purba, Ran, Started, Stop, Thread, Zygote};
 
 /// A selected test, as its caller hands it: its identity, which comes back
@@ -145,7 +148,15 @@ pub fn hand<T: Clone + Display, B>(
             let path = module.path.clone();
             match purba.zygote(&module) {
                 Started::Loaded(mut zygote, threads) => {
-                    run(&mut zygote, path, threads, tests, &mut blocked, &mut each)?;
+                    run(
+                        purba.py,
+                        &mut zygote,
+                        path,
+                        threads,
+                        tests,
+                        &mut blocked,
+                        &mut each,
+                    )?;
                 }
                 Started::Stopped(Stop { error, threads }) => each(Handed::Stopped {
                     path,
@@ -175,6 +186,7 @@ pub fn hand<T: Clone + Display, B>(
     reason = "hand is the one call of another part for a run, and it steps each zygote"
 )]
 fn run<T: Clone + Display, B>(
+    py: Python<'_>,
     zygote: &mut Zygote,
     path: FromRoot,
     threads: Vec<Error>,
@@ -187,7 +199,8 @@ fn run<T: Clone + Display, B>(
     }
     let mut tests = tests.into_iter();
     while let Some(test) = tests.next() {
-        match zygote.run(&test.function, &test.marks(blocked)) {
+        let (function, marks) = (test.function.as_str(), test.marks(blocked));
+        match waiting(py, || zygote.run(function, &marks)) {
             Gave::Ran(Ran {
                 result,
                 suppressed,
diff --git a/crates/execution/src/zygote.rs b/crates/execution/src/zygote.rs
index 0bcf4ded..99a83010 100644
--- a/crates/execution/src/zygote.rs
+++ b/crates/execution/src/zygote.rs
@@ -17,7 +17,7 @@ use purba_assertion::Verdict;
 use purba_fixtures::Changed;
 
 use crate::facts::{Called, Facts};
-use crate::fork::{Forked, fork, gone, hold, lost, wait};
+use crate::fork::{Forked, fork_followed, gone, hold, lost, wait, waiting};
 use crate::forked;
 use crate::frame::Message;
 use crate::interrupt::Window;
@@ -188,7 +188,7 @@ impl Purba<'_> {
             result,
             threads,
             reloads,
-        } = zygote.loaded();
+        } = waiting(self.py, || zygote.loaded());
         if let Err(error) = result {
             return Started::Stopped(Stop { error, threads });
         }
@@ -201,7 +201,7 @@ impl Purba<'_> {
             Ok(zygote) => zygote,
             Err(error) => return Started::Stopped(Stop { error, threads }),
         };
-        match zygote.loaded().result {
+        match waiting(self.py, || zygote.loaded()).result {
             Ok(()) => Started::Loaded(zygote, threads),
             Err(error) => Started::Stopped(Stop { error, threads }),
         }
@@ -219,7 +219,7 @@ impl Purba<'_> {
         let (tests_in, tests_out) = pipe().map_err(fork_error)?;
         let (frames_in, frames_out) = pipe().map_err(fork_error)?;
         let inherited = *INHERITED.get_or_init(hold);
-        match fork(self.py).map_err(fork_error)? {
+        match fork_followed(self.py).map_err(fork_error)? {
             Forked::Child => forked::zygote(
                 self,
                 module,
```

`sitecustomize.py`, on `PYTHONPATH`, with `STAND` set to the folder of the run. `REFUSE=0` refuses the fork of the zygote, and `REFUSE=1` the fork of a test's process:

```python
"""A stand-in for a debugger: it replaces os.fork, and a thread answers in each process that it follows."""
import _thread, os, sys, time
real, HERE = os.fork, os.environ["STAND"]
def note(text):
    with open(f"{HERE}/log", "a") as log: log.write(text + "\n")
def answer(level):
    while True:
        if os.path.exists(f"{HERE}/ask") and not os.path.exists(f"{HERE}/answer{level}"): open(f"{HERE}/answer{level}", "w").close()
        time.sleep(.01)
def start(level): _thread.start_new_thread(answer, (level,))  # threading.enumerate does not list it
LEVEL = 0
def fork():
    global LEVEL
    if os.environ.get("REFUSE") == str(LEVEL): raise BlockingIOError(11, "Resource temporarily unavailable")
    pid = real()
    if pid == 0:
        LEVEL += 1; note(f"follows level {LEVEL}"); start(LEVEL)
    return pid
if "purba" in sys.orig_argv[1]: os.fork = fork; start(0)
```

`test_stand.py`, in that folder:

```python
import os
import time


def test_asks() -> None:
    open("ask", "w").close()
    for _ in range(100):
        answers = sorted(name for name in os.listdir() if name.startswith("answer"))
        if len(answers) == 3:
            break
        time.sleep(0.01)
    assert answers == ["answer0", "answer1", "answer2"]
    assert len(answers) == 3
```

</details>
