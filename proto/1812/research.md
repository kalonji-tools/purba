# Where workers, async tests and a time limit meet: directions of other runners

Runners split on one question: **who holds the clock.** If the clock is inside the test's own process, as with a SIGALRM handler, a watchdog thread, a JavaScript `setTimeout` or Go's `-timeout` alarm, the test code can block it. Its only sure stop then kills the whole process, and every case in that process dies with it. If the clock is in the parent, as with cargo-nextest, it always fires. A parent clock pairs naturally with one process group per test, which also answers Ctrl-C and leaked children. Two runners (`go test`, CPython regrtest) use both layers: an in-process stop that prints stacks, and a parent kill as a backstop. At the async meeting point, two probes run for this survey show that raising an exception from a signal handler inside a running event loop does not stop the test cleanly. Under pytest-asyncio, the fixture's undo ran before the test body's `finally`. Under anyio, the test body **resumed** after the timeout, and a real hang hung the run. The one soft-then-hard stop built into the async machinery is `asyncio.Runner`'s Ctrl-C: the first SIGINT cancels the task, and the second raises `KeyboardInterrupt`. No Python runner applies that shape to a time limit.

Scope: only what issue #1777 (comment 8052366680) and issue #1780 (comment 8052309813) lack. The worker units, the loop-and-task placement, and the fork-copies-the-loop probe are in those comments and are not repeated here. Each link points at a named tag or commit. Lines marked *judgement* are mine. Lines marked *probe* come from the runs in the appendix.

---

## 1. Where the time limit is enforced, and what that does when cases run side by side

| direction | who | stops a test blocked in C code or a busy loop? | what dies on a hard stop |
|---|---|---|---|
| in-process signal raises an exception | pytest-timeout `signal` | no: the handler runs only between bytecodes | nothing; the run goes on |
| in-process watchdog thread, then `_exit` | pytest-timeout `thread`, regrtest `faulthandler` | yes, by ending the process | the whole process |
| in-process timer panics the binary | `go test -timeout` | yes, if the Go scheduler runs | the whole test binary |
| in-process event-loop timer | Jest, Vitest, Bun | no (a sync loop never times out) | nothing; the body keeps running |
| in-process watchdog thread interrupts the VM | Deno | yes | only the test |
| parent kills the test's process group | cargo-nextest | yes | only that test, and its children in the group |
| parent backstop behind an in-process stop | `go test`, regrtest | yes | the binary or the worker |
| event-loop cancel (`asyncio.timeout`, `fail_after`) | nobody ships it | no | the task only |

### 1a. In-process signal: SIGALRM, and the handler raises

- **Who:** pytest-timeout, `signal` method, the default where SIGALRM exists. The handler dumps the other threads' stacks and calls `pytest.fail()` ([README.rst L149-L164](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/README.rst?plain=1#L149-L164), [pytest_timeout.py L303-L315, L478-L495](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/pytest_timeout.py#L293-L326)).
- **Under parallel processes:** each xdist worker arms its own alarm, so this works per process. Off the main thread, pytest-timeout falls back to `thread` silently ([L297-L300](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/pytest_timeout.py#L297-L300)), because only the main thread may set a handler ([signal.rst L69](https://github.com/python/cpython/blob/v3.14.2/Doc/library/signal.rst?plain=1#L69)).
- **Across fork:** "The child does not inherit timers from its parent (setitimer(2), alarm(2), timer_create(2))" ([fork(2)](https://man7.org/linux/man-pages/man2/fork.2.html)). An alarm armed in a zygote is gone in each child. *Judgement:* the child must arm its own alarm after the fork.
- **Failure:** a handler cannot run while C code runs: "a long-running calculation implemented purely in C ... may run uninterrupted for an arbitrary amount of time" ([signal.rst L36-L50](https://github.com/python/cpython/blob/v3.14.2/Doc/library/signal.rst?plain=1#L36-L50)). The handler also replaces a SIGALRM handler that the code under test set: [pytest-timeout#230](https://github.com/pytest-dev/pytest-timeout/issues/230), open. For the async failures, see §2.
- **Cost:** one `setitimer` per test, and the process survives. It does not stop C code.

### 1b. In-process watchdog thread, then a hard exit

- **Who:** pytest-timeout `thread` starts one `threading.Timer` per test. It dumps captured output and stacks, then calls `os._exit(1)` ([L316-L325, L498-L535](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/pytest_timeout.py#L498-L535)). CPython regrtest calls `faulthandler.dump_traceback_later(timeout, exit=True)` around each test ([single.py L271-L281](https://github.com/python/cpython/blob/v3.14.2/Lib/test/libregrtest/single.py#L271-L281)). That function "is implemented using a watchdog thread" and calls `_exit` ([faulthandler.rst L149-L163](https://github.com/python/cpython/blob/v3.14.2/Doc/library/faulthandler.rst?plain=1#L149-L163)).
- **Under parallel processes:** under xdist the worker process dies, and xdist reports `worker 'gw0' crashed while running 'test_aio.py::test_hang'` and starts a new worker (*probe*, xdist 3.9.0 + pytest-timeout 2.4.0). The same report is open as a complaint: [pytest-timeout#137](https://github.com/pytest-dev/pytest-timeout/issues/137).
- **Across fork:** *judgement:* POSIX gives a forked child one thread ([fork(2)](https://man7.org/linux/man-pages/man2/fork.2.html)), so a watchdog thread started in a zygote does not exist in a child.
- **Failure:** no teardown, no JUnit XML ([README.rst L32-L49, L127-L147](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/README.rst?plain=1#L32-L49)). A `Popen` child of a fixture outlives the run, and a CI job hung on it: [pytest-timeout#159](https://github.com/pytest-dev/pytest-timeout/issues/159), open. The maintainer answered "no, there is nothing you can do" on the `thread` path.
- **Cost:** a thread per test, which the README calls "a relatively large overhead". *Judgement:* in a process per case, `_exit` loses only the one case, so the main cost (losing the run) goes away. The leaked children remain.

### 1c. In-process timer that panics the whole binary

- **Who:** `go test`. `startAlarm` is a `time.AfterFunc` that panics with `test timed out after ...` and lists `running tests:` ([testing.go L2941-L2961](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L2941-L2961)). The timer covers the whole binary, not each test.
- **Under parallel:** each `t.Parallel` test in that binary dies together. `t.Deadline()` exposes the binary's deadline so that a test can stop itself first ([L2318-L2322](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L2318-L2322)). `t.Context()` is cancelled "just before Cleanup-registered functions are called" ([L1739-L1746](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L1739-L1746)), so cooperative code gets a soft stop at normal test end, not at a timeout.
- **Cost:** one timer. A hang costs every later test in the package.

### 1d. Parent kills the test's process group

- **Who:** cargo-nextest. `slow-timeout` + `terminate-after` sends SIGTERM to the test's process group, waits `grace-period` (10 s by default), then sends SIGKILL ([slow-tests.md L92-L118](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/features/slow-tests.md?plain=1#L92-L118)). In code: the term signal goes out at [unix.rs L104](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/src/runner/unix.rs#L104), the grace sleep starts at L111, and SIGKILL follows when it expires ([L177-L184](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/src/runner/unix.rs#L177-L184)). `grace-period = "0s"` means SIGKILL at once ([L206-L212](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/src/runner/unix.rs#L206-L212)). On Windows a job object kills the tree with no grace.
- **Under parallel:** one process and one group per test, so a timeout kills one test and its group. The parent's clock does not depend on the test making progress.
- **Failure:** the cost is in signal plumbing. nextest spawns each test through a copy of itself to close a SIGTSTP race between fork and exec ([signal-handling.md L138-L190](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/architecture/signal-handling.md?plain=1#L138-L190)).
- **Cost:** a process per test (purba already has one per case) and a group per test. In-process stacks need the test's own SIGTERM handling.

### 1e. Two layers: an in-process stop, and a parent backstop

- **`go test`:** the binary is expected to end itself at `-timeout`. The go command gives it `-timeout` + max(1 min, WaitDelay), then sends `SIGQUIT` "in the hope that the program will print a stack trace", then kills it after `WaitDelay` ([test.go L825-L854](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L825-L854), [L1686-L1703](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L1686-L1703)). It kills the process, not a group.
- **regrtest `-j`:** the worker's faulthandler is the primary stop. The parent waits `min(timeout × 1.5, timeout + 5 min)` ([run_workers.py L484-L489](https://github.com/python/cpython/blob/v3.14.2/Lib/test/libregrtest/run_workers.py#L484-L489)), then calls `os.killpg(pid, SIGKILL)` on the worker's session ([L139-L164](https://github.com/python/cpython/blob/v3.14.2/Lib/test/libregrtest/run_workers.py#L139-L164), [L194-L206](https://github.com/python/cpython/blob/v3.14.2/Lib/test/libregrtest/run_workers.py#L194-L206)). Each worker starts with `start_new_session=True`, except tests that need a TTY ([worker.py L17, L61-L64](https://github.com/python/cpython/blob/v3.14.2/Lib/test/libregrtest/worker.py#L61-L64)). *Judgement:* a regrtest "test" is a whole test module, so its limit is per module, not per case.
- **Cost:** two timers. The stack dump comes from the inner layer, and the guarantee comes from the outer one.

### 1f. In-process event-loop timer (JavaScript)

Read by a helper agent at Jest v30.5.2, Vitest v5.1.2, Bun bun-v1.5.0 and Deno docs commit d80c71ec75a6. I did not re-read these sources.

- **Jest:** a timeout only rejects the race promise. The body keeps running, and `afterEach` still runs ([jest-circus utils.ts L196-L211](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-circus/src/utils.ts#L196-L211), [run.ts L427-L440](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-circus/src/run.ts#L427-L440)). Asking for an AbortSignal: [jest#15804](https://github.com/jestjs/jest/issues/15804), open.
- **Vitest:** `TaskDeadline` uses `setTimeout` in the worker ([deadline.ts L29-L35](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/deadline.ts#L29-L35)). `context.signal` aborts on timeout ([test-context.md L105-L114](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/test-context.md?plain=1#L105-L114)). A `while(true)` never times out ([context.ts L78-L84](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/context.ts#L78-L84)).
- **Bun:** the docs promise an "uncatchable exception" ([writing-tests.mdx L77](https://github.com/oven-sh/bun/blob/bun-v1.5.0/docs/test/writing-tests.mdx#L77)), but `while (true);` hangs: [bun#21277](https://github.com/oven-sh/bun/issues/21277), open. Under `--parallel`, the coordinator does not enforce `--timeout` on a hung worker: bun#49339, open.
- **Deno:** one watchdog OS thread per test file calls V8 `terminate_execution()`, which stops even `while (true) {}`, and the next test still runs ([deno PR #33815](https://github.com/denoland/deno/pull/33815), merged 2026-05-07; [docs index.md L145-L165](https://github.com/denoland/docs/blob/d80c71ec75a6/runtime/test/index.md#L145-L165)). *Judgement:* CPython has no matching "interrupt this thread at the next bytecode" primitive in the public API, apart from signals to the main thread.

### 1g. Event-loop cancel as the time limit

- Nobody ships it. pytest-asyncio's [#215 "Test timeout via marker kwargs"](https://github.com/pytest-dev/pytest-asyncio/issues/215) is open since 2021. dask asked for it because pytest-timeout "terminates the entire test process if a single test timeouts". [PR #216](https://github.com/pytest-dev/pytest-asyncio/pull/216) was closed unmerged on 2023-06-19. A 2023 comment on #215 adds that the timeout must turn off under a debugger. pytest-timeout already skips its timeout under a debugger ([README.rst L249-L256](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/README.rst?plain=1#L249-L256)).
- pytest-timeout offers hooks so that pytest-asyncio can point at the timed-out `await` "instead of the running loop iteration" ([README.rst L262-L269](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/README.rst?plain=1#L262-L269)). Neither the anyio plugin nor pytest-trio documents a per-test timeout.
- **Cost:** *judgement:* cheap, and the undo runs in the same task. It stops only a test that awaits, and does nothing for a sync hang inside the coroutine.

---

## 2. On timeout: the async test's task and the fixture's undo

- **pytest-timeout `signal` + pytest-asyncio 1.5.0** (*probe*): `Failed` was raised inside `selector.poll` in `run_until_complete`. The yield fixture's undo ran at +1.04 s in `Task-3`. **Then** the body printed `BODY CANCELLED` and `BODY FINALLY`, from the runner closing. The undo ran before the body's `finally`, so the order is inverted. The next test ran, and the whole run took 1.2 s.
- **pytest-timeout `signal` + anyio 4.16.0** (*probe*): the body printed `BODY RESUMED after sleep`, and the undo ran at +5.00 s, when the 5 s sleep ended. The test was still reported as `Failed: Timeout (>1.0s)`. With `sleep(1000)`, the run **hung** until the outer 15 s cap (exit 124). The mechanism is in the source: `run_test` cancels the runner task for any `BaseException` but re-raises an `OutcomeException` untouched ([_asyncio.py L2540-L2566](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/_backends/_asyncio.py#L2540-L2566)). *Judgement:* `pytest.fail()` from the SIGALRM handler is an `OutcomeException`, so the task survives. It then resumes when the fixture's undo re-enters the loop. The same bug with Ctrl-C was [anyio#1060](https://github.com/agronholm/anyio/issues/1060), closed and fixed ([versionhistory.rst L388-L390](https://github.com/agronholm/anyio/blob/0ddd02d6/docs/versionhistory.rst?plain=1#L388-L390)).
- **pytest-timeout and fixtures:** the limit covers setup, call and undo unless `func_only` is set. Under `signal`, "subsequent fixtures which need to be finalised might not have" a chance ([README.rst L205-L237](https://github.com/pytest-dev/pytest-timeout/blob/2.5.0/README.rst?plain=1#L205-L237)). The `thread` method runs no undo at all (§1b).
- **Soft then hard, by the parent:** nextest sends SIGTERM, waits a grace period, then SIGKILL (§1d). Vitest's fork worker gets SIGTERM, then SIGKILL after 500 ms, but only at shutdown, not per test ([forksWorker.ts L98-L108](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/pools/workers/forksWorker.ts#L98-L108), helper-read). `go test` sends SIGQUIT, then kills (§1e).
- **Soft then hard, inside asyncio:** `asyncio.Runner` handles SIGINT. The first one cancels the main task and wakes the loop. A second raises `KeyboardInterrupt` ([runners.py L159-L166](https://github.com/python/cpython/blob/v3.14.2/Lib/asyncio/runners.py#L159-L166)). A task that ends as `CancelledError` after an interrupt becomes `KeyboardInterrupt` ([L125-L132](https://github.com/python/cpython/blob/v3.14.2/Lib/asyncio/runners.py#L125-L132)). Runner installs this only on the main thread and only if the SIGINT handler is still `default_int_handler` ([L111-L118](https://github.com/python/cpython/blob/v3.14.2/Lib/asyncio/runners.py#L111-L118)). *Judgement:* the shape carries over to a time limit. A signal handler that only calls `task.cancel()` lets the `finally` and the undo run in that task, and a later hard stop stays available.
- **Teardown while the body still runs:** in Jest, `afterEach` runs while the timed-out body is still running (§1f). The pytest-asyncio probe above inverts the order in the same way.

## 3. Time limit and Ctrl-C

- **nextest:** each test is in its own process group, so the terminal's SIGINT reaches only nextest, and nextest forwards the same signal to each group ([signal-handling.md L44-L77](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/architecture/signal-handling.md?plain=1#L44-L77)). Units then get the timeout's grace period. A second signal means `RunBeginKill` with `SecondSignal` ([dispatcher.rs L1093-L1125](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/src/runner/dispatcher.rs#L1093-L1125)). A shutdown signal that arrives while a timed-out test is in its grace period kills it at once ([unix.rs L146-L153](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/src/runner/unix.rs#L146-L153)). nextest also forwards SIGTSTP and SIGCONT, and pauses the timeout clock and the grace clock while stopped ([unix.rs L127-L144](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/src/runner/unix.rs#L127-L144)).
- **regrtest:** workers run in their own session, so Ctrl-C reaches only the main process. On `KeyboardInterrupt`, the main process calls `stop_workers()`, which is `killpg(SIGKILL)` ([run_workers.py L617-L626](https://github.com/python/cpython/blob/v3.14.2/Lib/test/libregrtest/run_workers.py#L617-L626)). Workers get no soft stop.
- **Vitest:** the first Ctrl-C cancels the run and aborts `context.signal`. The second forces the stop, for a worker "stuck on synchronous thread blocking function call" ([stdin.ts L83-L93](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/stdin.ts#L83-L93), [poolRunner.ts L30-L46](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/pools/poolRunner.ts#L30-L46), helper-read).
- **asyncio.Runner:** the first SIGINT cancels and the second raises (§2). A runner that installs its own SIGINT handler turns this off.
- **Complaints:** [pytest-asyncio#219](https://github.com/pytest-dev/pytest-asyncio/issues/219): Ctrl-C during an async generator fixture's setup gave a `RuntimeError` (closed). [anyio#1060](https://github.com/agronholm/anyio/issues/1060): Ctrl-C did not stop a test that had an async fixture, and the test ran to completion (closed).

## 4. Leaked child processes and resources

- **nextest:** it kills the group on timeout. After a normal exit it kills nothing, but it marks a test **leaky** when the test's stdout or stderr stays open longer than `leak-timeout` (100 ms by default) after exit. `result = "fail"` turns that into LEAK-FAIL (since 0.9.95). A child that does not inherit those fds goes undetected ([leaky-tests.md L18-L88](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/features/leaky-tests.md?plain=1#L18-L88)). Leak detection is skipped under an interceptor ([executor.rs L1072-L1076](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/src/runner/executor.rs#L1072-L1076)).
- **`go test`:** the same pipe check runs through `exec.Cmd.WaitDelay`. It prints `*** Test I/O incomplete ... after exiting` ([test.go L1749-L1754](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L1749-L1754)). There is no process group, so a kill reaches only the binary.
- **regrtest:** `killpg` on the worker's session also reaches grandchildren, but only on timeout or interrupt (§1e).
- **pytest-timeout:** `os._exit` leaves `Popen` children running ([#159](https://github.com/pytest-dev/pytest-timeout/issues/159), open).
- **Bun:** on timeout it kills the processes the test spawned through `Bun.spawn`, `Bun.spawnSync` or `node:child_process` ([writing-tests.mdx L118-L120](https://github.com/oven-sh/bun/blob/bun-v1.5.0/docs/test/writing-tests.mdx#L118-L120), helper-read).
- **Jest:** `--detectOpenHandles` implies `--runInBand` ([CLI.md L206-L208](https://github.com/jestjs/jest/blob/v30.5.2/docs/CLI.md?plain=1#L206-L208)), so leak detection and workers exclude each other. **Deno:** its resource and op sanitizers are off by default since 2.8 ([sanitizers.md L47-L49, L81-L82](https://github.com/denoland/docs/blob/d80c71ec75a6/runtime/test/sanitizers.md#L47-L82)). Both helper-read.
- **Parent death:** Vitest runs a separate watchdog process that SIGKILLs workers "blocked on synchronous code" when the main process dies ([watchdog.ts L21-L29](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/workers/watchdog.ts#L21-L29), helper-read).

## 5. Event loop and fork: only what #1780 lacks

- **Timers and threads do not cross fork** ([fork(2)](https://man7.org/linux/man-pages/man2/fork.2.html)). An alarm or a watchdog thread armed in the zygote is gone in each case process. Whatever enforces the limit inside a case must be armed after the fork. A parent-side clock does not have this problem.
- **The signal handler belongs to the main thread.** If the case runs its loop on the main thread after fork, a SIGALRM or SIGTERM handler can reach the loop. `loop.add_signal_handler` or a plain handler that calls `task.cancel()` and `call_soon_threadsafe` is what `asyncio.Runner` does for SIGINT (§2). pytest-timeout silently drops to `thread` off the main thread (§1a).
- **Raising out of the loop leaves the task pending.** Both probes show it: the exception unwinds through `selector.poll` and `run_until_complete`, and the task is still alive. Whether it resumes then depends on who re-enters the loop next (§2).

## 6. Complaints at these meeting points

| issue | state | meeting point |
|---|---|---|
| [pytest-timeout#159](https://github.com/pytest-dev/pytest-timeout/issues/159) | open | `thread` timeout leaves a subprocess, and CI hangs |
| [pytest-timeout#137](https://github.com/pytest-dev/pytest-timeout/issues/137) | open | timeout under xdist shows as a worker crash |
| [pytest-timeout#72](https://github.com/pytest-dev/pytest-timeout/issues/72) | open | under `--boxed` (forked), the test process survives the timeout |
| [pytest-timeout#230](https://github.com/pytest-dev/pytest-timeout/issues/230) | open | `signal` method wipes the code's SIGALRM handler |
| [pytest-asyncio#215](https://github.com/pytest-dev/pytest-asyncio/issues/215) | open | asks for an asyncio-native timeout, because pytest-timeout kills the process |
| [anyio#1060](https://github.com/agronholm/anyio/issues/1060) | closed | Ctrl-C did not stop a test with an async fixture; the same path stays open for `OutcomeException` (*probe*) |
| [jest#15804](https://github.com/jestjs/jest/issues/15804) | open | a timeout does not stop the body; asks for an AbortSignal |
| [bun#21277](https://github.com/oven-sh/bun/issues/21277) | open | `while(true);` hangs despite `--timeout` |
| [vitest#11371](https://github.com/vitest-dev/vitest/issues/11371) | open | vmThreads: teardown timeout only logs, and a stuck worker lives on |

---

## Directions purba could take (*judgement*)

- **Clock in the parent:** the process that forks cases holds each case's deadline, and test code cannot block it.
- **A process group per case:** `setpgid` in the child right after fork. Ctrl-C then reaches only purba, and a hard stop is `killpg(SIGKILL)` on the case and its children.
- **Soft stop as a cancel:** the case's SIGTERM handler calls `task.cancel()` and wakes the loop (asyncio.Runner's SIGINT shape). The body's `finally` and the undo then run in the one task.
- **Never raise an outcome from a handler inside the loop:** both probes show the pending task survives, and under anyio it resumed.
- **Hard stop after a grace period:** SIGKILL the group (nextest: SIGTERM, then 10 s, then SIGKILL; Vitest's shutdown waits 500 ms). C code ignores Python handlers, so only the parent can end that case.
- **First Ctrl-C = soft stop to every running case, second = SIGKILL to every group:** nextest, Vitest and asyncio.Runner all do this.
- **Arm nothing in the zygote:** alarms and watchdog threads do not cross fork, so a parent clock needs nothing armed there.
- **Leak check by pipe EOF after exit:** nextest and go flag a child that holds the case's stdout or stderr. A `killpg` after a normal exit would also clean children left in the group. The pipe wait costs time only when a pipe stays open.
- **Stacks on timeout:** a stack dump needs an in-process hook, such as a `faulthandler.register` on the soft signal, before the hard kill (the go SIGQUIT and regrtest faulthandler shape).

---

## Appendix: probes

All runs used `uv run --no-project --python 3.13 --with pytest --with pytest-timeout --with pytest-asyncio --with anyio --with pytest-xdist python -I -m pytest -p no:cacheprovider -s -q -o asyncio_default_fixture_loop_scope=function`. The resolved versions were pytest 9.2.0, pytest-timeout 2.4.0 (PyPI; the GitHub tag read above is 2.5.0), pytest-asyncio 1.5.0, anyio 4.16.0, pytest-xdist 3.9.0, and CPython 3.13.13. The anyio traceback line `_asyncio.py:2546 in run_test` matches the source at 0ddd02d6.

Test module: a yield fixture `fx` prints `TEARDOWN ran at +Xs`. `test_hang(fx)` has `@pytest.mark.timeout(1)` and runs `await asyncio.sleep(5)` inside try, `except CancelledError`, `finally`, printing each branch. `test_next` prints. The anyio copy used `@pytest.mark.anyio` with an `anyio_backend` fixture that returns `"asyncio"`.

| run | output order | elapsed |
|---|---|---|
| pytest-asyncio, `signal`, `asyncio_mode=auto`, `-p no:anyio` | TEARDOWN +1.04s Task-3 → BODY CANCELLED → BODY FINALLY → NEXT; 1 failed 1 passed | 1.2 s |
| anyio, `signal`, `-p no:asyncio` | BODY RESUMED → BODY FINALLY → TEARDOWN +5.00s → NEXT; 1 failed 1 passed | 5.2 s |
| anyio, `signal`, `sleep(1000)`, outer `timeout 15` | no output; killed by the outer cap, exit 124 | 15.0 s |
| pytest-asyncio, `--timeout-method=thread`, `-n 2` | `worker 'gw0' crashed while running 'test_aio.py::test_hang'`; 1 failed 1 passed | 2.3 s |

Unchecked: anyio with no async fixture, trio as the backend, 3.14, and the faulthandler watchdog after fork in CPython's own code.
