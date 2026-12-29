## Probe 5: what each answer to the open decision keeps

The post pass of `f8cda6b7` found a second cost of the change, which the pull request did not name. debugpy reads the same mark, so an editor's breakpoint in an `atexit` function of a test stops no more. So this probe builds the other answers and measures each one.

**The builds:** wheels of `f6816afa`, of the crates of [`f8cda6b7`](https://github.com/kalonji-tools/purba/commit/f8cda6b7d60b9a7bec0dd985234ce1bba2caabf0), and of two trials on those crates. Linux, CPython 3.12.15, 3.13.13 and 3.14.4, and debugpy 1.8.23. Each version that ran gave the same result in each cell. The last row ran on `f6816afa` with 3.13.13 only.

- **only when needed**: `join` marks the main thread before it joins the first thread that is not a daemon.
- **put back**: `join` marks it as the head does, and marks it as running again after the join, when no other thread is alive.

| an `atexit` function of a test | `f6816afa` | the head | only when needed | put back | plain Python |
|---|---|---|---|---|---|
| forks a process that leaves a thread: does that thread end its work? | yes | no | yes | yes | no |
| the same, and the test leaves a thread that sleeps 0.2 s | yes | no | no | yes | not run |
| the same, and the test leaves a daemon thread that sleeps 9 s | yes | no | yes | no | not run |
| holds an editor's breakpoint: does debugpy stop there? | yes | no | yes | yes | no |
| the same, and the test leaves a thread that sleeps 0.2 s | yes | no | no | yes | not run |
| calls `breakpoint()`: does pdb stop there? | yes | yes | not run | not run | not run |

Each run exits 0, and no line names a loss. Row 1 also ran on 3.14.10 free-threaded, with the same results but for plain Python, which did not run there.

On 3.15.3, the thread of row 1 ends its work in plain Python, on `f6816afa`, and on a wheel with the diff of the spec.

Both trials pass 7 of the 8 new tests on 3.12, 3.13, 3.14 and 3.14 free-threaded. Test 6 fails on both, since `threading.main_thread().is_alive()` is then `True` in an `atexit` function.

"Put back" also ran on 3.12.15 with several threads that wait for the main thread at once: 700 runs of the project of probe 2, and 200 runs with 6 daemon threads. No run had a false error, or lost a real one. Without its check for other threads, 191 of the 200 had a false error.

The commands:

```bash
purba test_it.py
python -Xfrozen_modules=off -m debugpy --listen 127.0.0.1:<port> --wait-for-client purba test_end.py
```

A small client that speaks the protocol of an editor set the breakpoint at `print("first", first)`, and followed each fork.

<details>
<summary>The two modules</summary>

`test_it.py`, for the forked process. The second form adds `threading.Thread(target=time.sleep, args=(0.2,)).start()` to the test, and the third adds `threading.Thread(target=time.sleep, args=(9,), daemon=True).start()`.

```python
import atexit
import multiprocessing
import threading
import time
from pathlib import Path


def slow() -> None:
    time.sleep(0.5)
    Path("ended").write_text("child thread ran to its end")


def child() -> None:
    threading.Thread(target=slow).start()


def ended() -> None:
    process = multiprocessing.get_context("fork").Process(target=child)
    process.start()
    process.join()


def test_forks_in_atexit() -> None:
    atexit.register(ended)
    assert int("41") == 41
```

`test_end.py`, for the breakpoint:

```python
import atexit
import threading
import time


def ended() -> None:
    first = 1
    print("first", first)
    time.sleep(0.6)
    second = 2
    print("second", second)


def test_one() -> None:
    atexit.register(ended)
    got = 41
    assert got == 41
```

</details>

<details>
<summary>The diff of "only when needed"</summary>

```diff
@@ -373,7 +373,6 @@
     for call in calls.call_method0("__reversed__")?.try_iter()? {
         call?.call0()?;
     }
-    worker.hook.get().end_main(py)?;
     loop {
         let mut joined = false;
         let threads = match worker.hook.get().others(py) {
@@ -383,6 +382,7 @@
         for thread in threads {
             let thread = thread.bind(py);
             if !thread.getattr("daemon")?.is_truthy()? {
+                worker.hook.get().end_main(py)?;
                 thread.call_method0("join")?;
                 joined = true;
             }
```

</details>

<details>
<summary>The diff of "put back"</summary>

```diff
crates/execution/src/forked.rs
@@ -380,6 +380,7 @@
             Ok(threads) => threads,
             Err(err) => return Ok(Some(err)),
         };
+        let none = threads.is_empty();
         for thread in threads {
             let thread = thread.bind(py);
             if !thread.getattr("daemon")?.is_truthy()? {
@@ -388,6 +389,9 @@
             }
         }
         if !joined {
+            if none {
+                worker.hook.get().begin_main(py)?;
+            }
             return Ok(None);
         }
     }
crates/execution/src/thread.rs
@@ -165,6 +165,25 @@
         }
         Ok(())
     }
+
+    /// Marks the main thread as running again, once no thread waits for it.
+    pub fn begin_main(&self, py: Python<'_>) -> PyResult<()> {
+        let main = self.main_thread.bind(py).call0()?;
+        let made = py.import("_thread")?;
+        for place in ["_os_thread_handle", "_handle"] {
+            if main.hasattr(place)? {
+                let handle = made.call_method1("_make_thread_handle", (main.getattr("ident")?,))?;
+                return main.setattr(place, handle);
+            }
+        }
+        if main.hasattr("_tstate_lock")? {
+            let lock = made.call_method0("allocate_lock")?;
+            lock.call_method0("acquire")?;
+            main.setattr("_tstate_lock", lock)?;
+            main.setattr("_is_stopped", false)?;
+        }
+        Ok(())
+    }
 }
 
 static HOOK: PyOnceLock<Py<Hook>> = PyOnceLock::new();
```

</details>

macOS did not run.

Assisted-by: Claude:claude-opus-5-6
