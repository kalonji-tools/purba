# Each test runs in a process of its own

## Context and Problem Statement

When the tests of a module share one interpreter, a test can fail for what an earlier test left.

| fact | source |
|---|---|
| the text of click's tests showed none of its 3 leaks, because each is behind a call | [RESULTS.md at 1e0ef962](../evidence/each-test-runs-in-a-process-of-its-own/isolation-and-fork-costs/RESULTS.md) |
| click's 1,978 tests ran in 2.4 s in one interpreter, and in 16.0 s with a fork for each test | the same |
| for each test after the first: a fork 0.9 ms, a forkserver with the module preloaded 3.7 ms, a spawn 53 ms | the same |
| the forkserver ignored a preload that raised `ImportError`, and the module body ran 6 times for 5 tests | the same |
| forkserver is "Available on POSIX platforms which support passing file descriptors over Unix pipes", spawn is "Available on POSIX and Windows platforms", and on macOS "The _fork_ start method should be considered unsafe" | [Python's documentation](https://docs.python.org/3/library/multiprocessing.html) |
| on macOS 26 with Python 3.14, a child crashed in 34 of 40 calls to an Apple framework that its parent called, and in 0 of 40 when the probe forked a zygote that loaded the module and forked the test | [4_zygote macos-latest py3.14.txt L223-L230 in run 43643867901, job 132597164821](../evidence/each-test-runs-in-a-process-of-its-own/zygote-crash-counts-on-macos/4_zygote%20macos-latest%20py3.14.txt#L223-L230), [4_zygote macos-latest py3.14.txt L196-L203 in run 43643867901, job 132597164821](../evidence/each-test-runs-in-a-process-of-its-own/zygote-crash-counts-on-macos/4_zygote%20macos-latest%20py3.14.txt#L196-L203) of [a probe of a zygote in Python](https://github.com/kalonji-tools/purba/tree/eff7a9d/research/macos-start/zygote) |
| on a wheel of `main` at `73894a3b` in the dev profile, on CPython 3.12.14, a test that skips takes 5.44 ms in a module of 100 tests whose load leaves a daemon thread alive, 9.72 ms in one of 250 and 18.05 ms in one of 500; with no thread, it takes 0.84 ms to 0.99 ms | [issuecomment-7415874388.md L3, L15](../evidence/each-test-runs-in-a-process-of-its-own/threaded-load-probe/issuecomment-7415874388.md) |
| when the load of a module leaves a Python thread alive, a replay loads the module in its own process, as a test's process does | [`zygote.rs` L766-L773 and L864-L876 at `74bd5cb6`](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/zygote.rs#L766-L876) |
| before Python joins the threads at its end, it stops the idle workers of each open executor | CPython's [`threading.py` L1531-L1543](https://github.com/python/cpython/blob/v3.13.13/Lib/threading.py#L1531-L1543), [`concurrent/futures/thread.py` L23-L37](https://github.com/python/cpython/blob/v3.13.13/Lib/concurrent/futures/thread.py#L23-L37) and [`concurrent/futures/process.py` L98-L112](https://github.com/python/cpython/blob/v3.13.13/Lib/concurrent/futures/process.py#L98-L112) |
| after that stop, and before it joins the threads, Python marks its main thread as done, since another thread can wait for it; the mark has a place of its own on each of 3.12, 3.13 and 3.14 | CPython's `threading.py`, [L1597-L1604 at 3.12.15](https://github.com/python/cpython/blob/v3.12.15/Lib/threading.py#L1597-L1604), [L1523-L1543 at 3.13.13](https://github.com/python/cpython/blob/v3.13.13/Lib/threading.py#L1523-L1543) and [L1579-L1580 at 3.14.4](https://github.com/python/cpython/blob/v3.14.4/Lib/threading.py#L1579-L1580) |
| from that stop on, Python raises a `RuntimeError` in a thread that gives work to an executor | CPython's [`concurrent/futures/thread.py` L172-L174](https://github.com/python/cpython/blob/v3.13.13/Lib/concurrent/futures/thread.py#L172-L174) and [`concurrent/futures/process.py` L794-L796](https://github.com/python/cpython/blob/v3.13.13/Lib/concurrent/futures/process.py#L794-L796) |
| on a wheel of `3070ee3b`, a test whose thread outlives it and then gives work to an executor gets a project error; an `atexit` function that does so writes its error to stderr, and the run exits 0; a test whose timer starts itself again holds the run | [issuecomment-8156641267.md L77, L80, L81](../evidence/each-test-runs-in-a-process-of-its-own/late-thread-probe/issuecomment-8156641267.md) |
| at `6c8764b7`, a worker that outlives its test and then gives work to its executor loses that work; the test passes, and the run exits 0 with no error | [issuecomment-8157566012.md L24](../evidence/each-test-runs-in-a-process-of-its-own/late-thread-probe/issuecomment-8157566012.md) |
| at `e18c9447` on CPython 3.12 to 3.14, a worker of an executor that waits for the main thread holds the run; the thread of a process that an `atexit` function forks is cut off, and the run exits 0; a daemon thread that waited for the main thread, and raises while another thread runs, gives a project error | [issuecomment-8168357357.md L9-L11](../evidence/each-test-runs-in-a-process-of-its-own/main-thread-probe/issuecomment-8168357357.md) |
| debugpy 1.8.23 drops the events of a thread that is done; at `37d9c681`, it stops neither at a breakpoint of an editor nor at a `breakpoint()` in an `atexit` function of a test, and in plain Python at neither; at `f6816afa`, it stops at both; at `f6816afa` and `f8cda6b7`, `pdb` stops at a `breakpoint()` there | debugpy's `_pydevd_sys_monitoring.py` [L307-L315](https://github.com/microsoft/debugpy/blob/v1.8.23/src/debugpy/_vendored/pydevd/_pydevd_sys_monitoring/_pydevd_sys_monitoring.py#L307-L315) and [L1511](https://github.com/microsoft/debugpy/blob/v1.8.23/src/debugpy/_vendored/pydevd/_pydevd_sys_monitoring/_pydevd_sys_monitoring.py#L1511), [issuecomment-8169417495.md L11-L12](../evidence/each-test-runs-in-a-process-of-its-own/main-thread-probe/issuecomment-8169417495.md), and [issuecomment-8168957873.md L17](../evidence/each-test-runs-in-a-process-of-its-own/main-thread-probe/issuecomment-8168957873.md) |
| a module forks as it loads, and the process that purba started waits for the forked one and then raises; on `main` at `188847f6`, its test passes in 120 of 120 runs on CPython 3.12 to 3.14; on a prototype that ends the forked process after the load, each run gives the error of the load | [forks-main.txt L19-L21 at 62f9a3d6](../evidence/each-test-runs-in-a-process-of-its-own/forked-load-probe/forks-main.txt#L19-L21), [forks-both.txt L16-L18 at 62f9a3d6](../evidence/each-test-runs-in-a-process-of-its-own/forked-load-probe/forks-both.txt#L16-L18), [`test_waits_raises.py` at `62f9a3d6`](../evidence/each-test-runs-in-a-process-of-its-own/forked-load-probe/test_waits_raises.py) |

## Considered Options

- **One interpreter for the tests of a module.** click's tests leak through it.
- **The tests whose text shows them isolated share one interpreter.** The text of click's tests showed none of its leaks.
- **The forkserver of `multiprocessing` loads the module.** It ignores a preload that raises `ImportError`, and the module body then runs for each test.
- **A thread alive at the first expectation gives a replay for each expectation but the last.** No replay would then read the last expectation alone.
- **Mark the main thread as done only when a thread that is not a daemon outlives the test.** What an `atexit` function reads would then depend on the threads that the test leaves.
- **Take the mark back after the join.** An `atexit` function can then read that the main thread is alive, unlike in plain Python.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md`

**Area:** execution

**Each [test](../../CONTEXT.md#test) runs in a process of its own.**
No change that a test makes in memory reaches another test.
A crash ends one test, and not the run.

- **A [zygote](../../CONTEXT.md#zygote) of purba's own loads the module once, and forks each test.** purba sees a failed load itself.
- **A module that fails to load gives one project error.** The zygote then forks no test.
- **A process that a load forks says nothing of the load, and runs no test.** When it goes on to the end of the load, purba ends it there. So an error of the load, or its exit, comes from the process that purba started.
- **macOS starts each test as Linux does.** A test that the probe's zygote forked crashed in no call to an Apple framework.
- **A Python thread alive after the load makes each test load the module in its own process.** A fork keeps only the thread that called it. A thread of the module would not run in the test. The cases of such a module run one at a time, as [cases run one at a time if each test loads the module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome) says.
- **A file descriptor or a shared mapping that the load leaves does the same.** [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) holds why.
- **A process that the load leaves alive does the same.** [A load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) holds why.
- **A test whose process ends before its outcome has the outcome `raised`.** The line names the signal, `raised: its process died by SIGABRT`, or the exit code, `raised: its process exited 0 before its outcome`. A case that its time limit stopped is `timed out` instead, as [at its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says.
- **After its test returns, the test's process stops the idle workers of each executor, and marks its main thread as done. It then joins each thread that is not a daemon, until none is alive, and runs the test's `atexit` functions.** So a thread that waits for the main thread goes on, as it does in Python. A thread that gives work to an executor after that stop gets a `RuntimeError`, as Python gives it. The error charges the test when it ends the thread. A daemon thread ends with the process.

  Before the join, execution checks each child of the test's process, as [purba ends each child that the process of a case leaves alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) says.
- **Each process runs only the `atexit` functions that it registered.** So the functions that a load registered run once, at the end of the zygote, unless each test loads the module in its own process. A process that a [holder](../../CONTEXT.md#holder) forked is an exception, and also runs those that the standard library registered in the holder. A holder refuses a library that registers one itself, as [a holder loads the libraries at the top of a module](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) says.
- **At its first [expectation](../../CONTEXT.md#expectation), the test's process forks once for each later expectation, one fork at a time, before any reading.** Each fork reads its one expectation alone, and ends by `_exit` with what it read as its exit code. No `finally` block, `atexit` function or join of a thread runs in it. The test's process then reads each expectation in order. After a first interrupt, it forks no more, as [a first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome) says.

  A fork that sees a stock change in its reading, or a fingerprint raise, sends purba a project error instead. The test's process forks no more after that.

  An expectation whose two readings differ gives a project error. [A test that does not repeat is a breach of its case](a-test-that-does-not-repeat-is-a-breach-of-its-case.md#decision-outcome) says how purba finds the cause, and when the case keeps its outcome. A fork whose reading reaches an assert ends at that assert, and gives a project error. An operating system that refuses the fork gives a project error too.
- **When a Python thread is alive at the first expectation, the test's process forks none, since a fork keeps only the thread that called it.** The zygote then forks a [replay](../../CONTEXT.md#replay) for each later expectation. It forks them one at a time, after the test's process ends. It forks none when an error of the case ends its replays, as [the line of the error says](a-line-beside-an-outcome-travels-whole.md#decision-outcome). It also forks none when an interrupt landed in the test's step, or when the module's process ended before the test's process did.

  A replay starts as a test's process does. It sends purba a frame of what it read, and of each error of its own. When a first interrupt reached the run, the zygote sends purba a frame of that interrupt once the replay ends. A replay sends no error of a thread, since the case already sent each one.

  A replay that ends with no reading counts as one that raised. One that its time limit stopped makes its case `timed out` instead. A replay whose reading reaches an assert gives a project error, and runs on to the end of its test. It writes nothing to stdout or stderr, since the case already wrote the test's output once.
- **A case that holds, at the first expectation, a file descriptor that it opened gets a replay for each later expectation too.** [A case that holds a file descriptor it opened reads its later expectations by replay](a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md#decision-outcome) holds why.
- **A case that holds, at the first expectation, a shared mapping that it made gets a replay for each later expectation too.** [A case that holds a shared mapping it made reads its later expectations by replay](a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md#decision-outcome) holds why.
- **After each fork that reads an expectation alone, execution puts the case's temporary directory back.** A case with a live child gets no put-back. Any other case whose directory execution cannot copy gets a replay for each later expectation instead. [purba puts a case's temporary directory back after each fork that reads an expectation alone](purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone.md#decision-outcome) holds why.
- **purba decides the outcome of each case, after its last replay.** The test's process sends the facts of its case.
- **A module's process that ends before a replay of a case sends its reading counts for the case as a refused fork.** [The kinds record](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) places it in the order of the case's line. Each line that names the end says how the process ended: `the module's process died by SIGKILL`. Each later test that did not start then prints as blocked by that end. [purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) says how a later test that runs by then ends. When tests of the module are left, one line of the module names the end, unless the line of the case names it.
- **purba adds to a test only what the test names, folders on `sys.path`, a temporary directory, seeds, `PYTHONHASHSEED`, three streams, and the next item's additions.** [purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) and [purba puts the folders of pythonpath after the base folder](purba-puts-the-folders-of-pythonpath-after-the-base-folder.md#decision-outcome) hold the folders. [A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger](a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md#decision-outcome) holds the streams. Each case and each replay gets a temporary directory of its own. [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) and [a replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) hold the temporary directory. [purba seeds `random` in each case, and a replay and a reader draw what their case drew](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) and [purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) hold the seeds and `PYTHONHASHSEED`.
- **purba also adds `ctypes` where Python has it, `faulthandler`, a handler of SIGUSR1 and an audit hook.** [At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) holds why it adds the last three. [A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger](a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md#decision-outcome) gives the hook a second job.
- **For a module with an async test, purba imports `asyncio` before it forks a test.** So a sync test of that module finds `asyncio` imported. An async case also gets a loop and a task, as [purba runs an async case on a loop of its own](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome) says. purba replaces `create_task` and `call_exception_handler` of that loop, and its `time` while a check waits. It sets a `ContextVar` for the call of the test. [purba cancels and names each task that an async case leaves](purba-cancels-and-names-each-task-that-an-async-case-leaves-and-the-case-keeps-its-outcome.md#decision-outcome) holds why.
- **On Linux, purba also adds a mark and the file that libffi may keep open.** [purba ends each child that the process of a case leaves alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) holds the mark, a limit that Linux does not enforce. [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) holds why purba loads `ctypes` and opens that file.
- **A replay, and a process that reads an expectation alone, also get a `breakpoint` that does nothing where the test set no hook.** [A debugger stops only in the tester's code, and in the process of the case](a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md#decision-outcome) holds why.

```mermaid
sequenceDiagram
  participant purba
  participant zygote
  participant test as test's process
  participant alone as fork for a later expectation
  participant replay as replay of a later expectation
  purba->>zygote: fork
  zygote->>zygote: load the module once
  loop each selected test
    purba->>zygote: the test's name
    zygote->>test: fork
    alt no Python thread alive, no file descriptor that the case opened, no shared mapping that it made, and a live child or a temporary directory that execution copied, at the first expectation
      loop each expectation after the first
        test->>alone: fork, at the first expectation
        alone->>test: what it read, as its exit code
        test->>test: put the case's temporary directory back, when no child of the case lives
      end
    end
    test->>purba: the facts of the case, then the error of each thread
    test->>zygote: ends
    zygote->>purba: how the test's process ended
    opt a Python thread alive, a file descriptor that the case opened, a shared mapping that it made, or no live child and a temporary directory that execution cannot copy, at the first expectation
      loop each expectation after the first
        purba->>zygote: a replay of the test, for that expectation
        zygote->>replay: fork
        replay->>purba: what it read, as a frame
        replay->>zygote: ends
        zygote->>purba: how the replay ended
      end
    end
    opt the two readings of an expectation differ
      loop up to 6 times, until a reading differs from the earlier one of its kind
        purba->>zygote: a replay of the test, for that expectation, in order or alone
        zygote->>replay: fork
        replay->>purba: what it read, as a frame
        replay->>zygote: ends
        zygote->>purba: how the replay ended
      end
    end
    purba->>purba: decide the outcome, in one order
  end
```

The figure shows a module that needs no [holder](../../CONTEXT.md#holder). [A holder loads the libraries at the top of a module](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) holds which process forks the zygote.
[Each fact about a run is found once, by the part that sees it, and crosses as plain data](each-fact-is-found-once-by-the-part-that-sees-it.md#decision-outcome) holds why a child of the zygote sends facts, and purba decides.
[A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) holds how a replay ends, and what purba checks after it.

**Downside:**

- **A tester pays a fork for each test.**
- **A raise in a process that a load forked gives no line.** The run can exit 0.
- **A module whose load leaves a Python thread alive runs its body and its `atexit` functions once more than its tests and their replays.**
- **The time of a module whose load leaves a Python thread alive grows with the square of the number of its tests.** Each test's process loads the whole module again. In the probe of a threaded load, the time of a test grew with the number of tests in its module. The probe is in [issuecomment-7415874388.md L3](../evidence/each-test-runs-in-a-process-of-its-own/threaded-load-probe/issuecomment-7415874388.md). The square is a judgement from the three sizes that the probe measured.
- **A thread that `threading` does not know stays in the zygote when the zygote forks.** A thread that a framework starts below Python is such a thread. A lock that it held stays locked in each test's process. One that a library starts in a [holder](../../CONTEXT.md#holder) stays there, so the top of the module lacks it too.
- **A thread that `_thread` starts and that outlives the process of its test gives no line.** The run can exit 0.
- **A test whose threads start each other without end holds the run until its time limit.** A timer that starts itself again does so.
- **A test whose thread outlives it and ends with that `RuntimeError` gets a project error, though it passed.**
- **Work that a worker of an executor gives to an executor after the stop is lost, and no line says so.** Python keeps the `RuntimeError` in the worker's `Future`. The run can exit 0.
- **An `atexit` function that gives work to an executor fails.** Its error is a project error beside the outcome of the test, as [an exception that CPython ignores is a project error](of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md#decision-outcome) says.
- **For the executors, purba uses two private names of `threading`, `_SHUTTING_DOWN` and `_threading_atexits`.** A later version of Python can drop them. With no `_threading_atexits`, purba joins no thread, and loses the error of each one that still runs.
- **purba marks the main thread as done through private names of `threading` that differ between 3.12, 3.13 and 3.14.** A later version of Python can use another one. purba then marks nothing, and a thread that waits for the main thread holds the run until the time limit. If the name stays and its call raises, purba joins no thread, and loses the error of each one that still runs.
- **A worker of an executor that waits for the main thread holds the run until the time limit.** Python waits for each worker before it marks its main thread as done.
- **On 3.12 to 3.14, as in Python, a process that an `atexit` function of a test forks does not wait for its threads.** They end with the process, and no line says so. The run can exit 0.
- **A module's process that ends after purba got each reading of its last test gives no line, unless its time limit stopped it.** The run can exit 0. [At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) holds that line.

## Confirmation

`mise run test:wheel` checks that a global that one test changes keeps the value of the import in the next test.
It checks that a module body runs once for all its tests, and once more for each test when the body leaves a thread alive.
It checks that a test whose process dies by a signal, or exits before its outcome, prints `raised`.
It checks that each other test then keeps its line.
It checks that the error of a thread that is not a daemon charges its test, and that an endless daemon thread charges nothing.
When a thread outlives its test and starts another, it checks that the error of the second charges the test too.

When a load forks a process that goes on, it checks that each test, and each `atexit` function of the load, runs once.
It checks that an error of such a load, or its exit, still shows.

It checks that a test ends when it leaves an executor of threads open, and that no worker is alive when its `atexit` function runs.
It checks that a test ends when it leaves an executor of processes open.
When a thread that outlives its test is the first to load an executor, it checks that Python's `RuntimeError` charges the test.
It checks that a Ctrl-C ends the wait for a busy worker of an executor.

It checks that a test ends when it leaves a thread that waits for the main thread, and when its module starts such a thread.
It checks that the error of such a thread charges the test, and that the error of such a daemon thread does too.
When two threads wait for the main thread at once, it checks that they add no error, and hide none.
It checks that the error of a thread charges the test after the test shuts `threading` down itself.
It checks that the error of a thread charges the test when purba finds no way to mark the main thread.
It checks that the main thread is done in an `atexit` function, and alive for a worker of an executor that outlives the test.

It checks that a reading which changes what a later expectation reads gives a project error.
It checks that a Python thread alive at the first expectation gives a replay for each later expectation.
It checks that a replay refuses an expectation whose value an earlier reading changed.
The `wheel` job runs these checks on Linux and on macOS.

[purba cancels and names each task that an async case leaves, and the case keeps its outcome](purba-cancels-and-names-each-task-that-an-async-case-leaves-and-the-case-keeps-its-outcome.md#decision-outcome) holds what purba does with a task that an async case leaves.

[A worker loads each module once, and command hands each module once](a-worker-loads-each-module-once.md#decision-outcome) holds how often a module loads.
[A test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome), [A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) and [A test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) say what a test is.
[A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md#decision-outcome) holds where a test resets what the load of its module left.

## Evidence

- **[isolation-and-fork-costs](../evidence/each-test-runs-in-a-process-of-its-own/isolation-and-fork-costs/).** The results of a prototype on whether the text of a test shows that the test is isolated. A detector compared snapshots of state around each test of click and 9 planted tests with what the text showed. The run timed click's 1,978 items with and without a fork for each test, and ran each row three times.
- **[zygote-crash-counts-on-macos](../evidence/each-test-runs-in-a-process-of-its-own/zygote-crash-counts-on-macos/).** The log of the `zygote macos-latest py3.14` job of run 43643867901, on macOS 26.7.2 with Python 3.14.10. The job ran each module 10 times in a zygote and 10 times flat. It ran each of the 5 cases of the control script 10 times. It counted the outcomes of each part.
- **[threaded-load-probe](../evidence/each-test-runs-in-a-process-of-its-own/threaded-load-probe/).** The agent's probe on [A thread alive after the load makes each test load the whole module again, and no record names what that costs](https://github.com/kalonji-tools/purba/issues/1407), as it read on 2026-12-04. It times modules of 1 to 500 skipped tests on a wheel of `73894a3b`, with and without a daemon thread that outlives the load. A test takes 5.44 ms at 100 tests and 18.05 ms at 500 with the thread, and 0.99 ms and 0.90 ms without it.
- **[late-thread-probe](../evidence/each-test-runs-in-a-process-of-its-own/late-thread-probe/).** The agent's two probes on [fix: stop the workers of an executor that a test leaves open](https://github.com/kalonji-tools/purba/pull/1920), as they read on 2026-12-28. The first ran five modules on wheels of `1fbce502` and `3070ee3b`, and under pytest 9.2.0. The second ran a sixth module, whose worker gives work to its own executor.
- **[main-thread-probe](../evidence/each-test-runs-in-a-process-of-its-own/main-thread-probe/).** The agent's three probes on [fix: end a test whose thread waits for the main thread](https://github.com/kalonji-tools/purba/pull/1945), as they read on 2026-12-29. The first ran four modules on wheels of `f6816afa` and `e18c9447`, and three of them in plain Python. The second ran the two answers on the mark that this record does not take. The third ran debugpy on CPython 3.12 to 3.15.
- **[forked-load-probe](../evidence/each-test-runs-in-a-process-of-its-own/forked-load-probe/).** The counts of a prototype for [A module that forks as it loads, and goes on in both processes, hangs the run](https://github.com/kalonji-tools/purba/issues/2002), the script that made them, and the module `test_waits_raises.py`. The script ran six modules that fork as they load, on wheels of `188847f6` and of the prototype at `913e41ae`. On each wheel, it ran each module 40 times on each of CPython 3.12.15, 3.13.13 and 3.14.4. It ran on Linux, on 2027-01-01.
