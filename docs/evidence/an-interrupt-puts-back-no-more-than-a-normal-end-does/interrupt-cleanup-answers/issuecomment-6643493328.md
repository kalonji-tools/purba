## Answered, in two rounds

| # | question | answer |
|---|---|---|
| Q1 | what each part puts back | **nothing that a normal end leaves**. `sys.modules` keeps each module, and execution keeps its guard and its hooks. The process dies after the run |
| Q2 | the order of the parts | **unwind → purba's signal handler back → thread errors → the test's line → dispatch stops → count → Python finalizes → purba dies** |
| Q3 | the errors of threads that the interrupted test left | **they still print**, after the test's line |
| Q4 | Python's finalization | **it runs before purba dies**: the wait for threads, `atexit`, the flush of `sys.stdout` |
| Q5 | purba's signal handlers when the run ends | **they stay until the process dies**, after a normal end too |
| Q6 | a first interrupt during finalization | **it cuts the wait for threads**, then `atexit` and the flush run, and purba dies by the signal. A second one exits at once |

**The evidence for the rejected status quo.** On a wheel of 04ae25d, under Python 3.12.14, a test prints, registers an `atexit` function and leaves a thread that sleeps 4 s:

```
no signal                           SIGINT to the group at 2 s, in the wait for threads
test_fin.py::test_one unknown: …    test_fin.py::test_one unknown: …
1 test: 1 unknown                   1 test: 1 unknown
printed by test_one                 printed by test_one
                                    stderr: Exception ignored in: <module 'threading' …>
                                            … KeyboardInterrupt:
atexit ran, thread finished         atexit ran
exit 2 after 4 s                    exit 2: the Ctrl-C is lost
```

A test's print reaches the pipe after the count. [The skeleton crosses the seam in execution and assertion](https://github.com/kalonji-tools/purba/blob/04ae25d/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md?plain=1#L46) already names that cost, so nothing is filed.

**It can be built.** CPython's `_Py_Finalize` calls each `Py_AtExit` function after the flush ([`pylifecycle.c` L2461-L2598](https://github.com/python/cpython/blob/v3.15.2/Python/pylifecycle.c#L2461-L2598)). purba can die by SIGTERM or SIGHUP there, though CPython ends itself only by SIGINT.

## Spec

One pull request, no code. It closes this issue.

| file | change |
|---|---|
| `docs/decisions/an-interrupt-puts-back-nothing-that-a-normal-end-leaves-and-purba-dies-after-python-finalizes.md` | new record, drafted below |
| `docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md` L49 | ✋ one line after it: `[An interrupt puts back nothing that a normal end leaves, and purba dies after Python finalizes](an-interrupt-puts-back-nothing-that-a-normal-end-leaves-and-purba-dies-after-python-finalizes.md#decision-outcome) says what each part puts back.` AGENTS.md asks the two records to link each other |

Not in this pull request:

- **`CONTEXT.md`.** Finalization is Python's word, not purba's.
- **The record of what an interrupted run prints.** "After the count, purba dies by the first signal" stays true.
- **The code.** The map's slices build it.

### The record

`mise run lint:records` passes on this draft: no refusal. The Decision Outcome is a draft for the person to rewrite.

````markdown
# An interrupt puts back nothing that a normal end leaves, and purba dies after Python finalizes

## Context and Problem Statement

[An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) says what an [interrupt](../../CONTEXT.md#interrupt) stops.
[An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says how the run ends.
No record says what each part puts back, in what order, or how long purba's signal handlers live.

| fact | source |
|---|---|
| execution guards `os._exit` and hooks `threading.excepthook` once, for the life of the process | [`execution/src/lib.rs`](https://github.com/kalonji-tools/purba/blob/04ae25d8ed73a849e42fe3fc174cc13975a1d15e/crates/execution/src/lib.rs#L232-L234) |
| assertion leaves each module it loads in `sys.modules`, and puts back what was there only when the load raises or panics | [`assertion/src/lib.rs`](https://github.com/kalonji-tools/purba/blob/04ae25d8ed73a849e42fe3fc174cc13975a1d15e/crates/assertion/src/lib.rs#L184-L195) |
| reporting flushes each line that it writes | [`reporting/src/lib.rs`](https://github.com/kalonji-tools/purba/blob/04ae25d8ed73a849e42fe3fc174cc13975a1d15e/crates/reporting/src/lib.rs#L102-L112) |
| CPython finalizes, and only then ends itself by SIGINT | [CPython's `main.c`](https://github.com/python/cpython/blob/v3.15.2/Modules/main.c#L840-L849) |
| finalization waits for each thread, runs `atexit`, flushes `sys.stdout`, and then calls each `Py_AtExit` function | [CPython's `pylifecycle.c`](https://github.com/python/cpython/blob/v3.15.2/Python/pylifecycle.c#L2285-L2300), [L2461-L2598](https://github.com/python/cpython/blob/v3.15.2/Python/pylifecycle.c#L2461-L2598) |
| an exception in the wait for threads turns each thread left into a daemon, and finalization goes on | [CPython's `pylifecycle.c`](https://github.com/python/cpython/blob/v3.15.2/Python/pylifecycle.c#L3818-L3835) |

## Considered Options

- **Each part puts back what it changed in the process.** Rejected. The process dies after the run, and execution installs its guard and its hook once for the process.
- **Each part leaves the process as a normal end leaves it.** Chosen. Nothing that a part changes outlives the process.
- **A signal after the run returns reaches Python's own signal handler, as today.** Rejected. Python reports a Ctrl-C in its wait for threads as ignored, and the run exits with its own code.
- **purba's signal handlers stay until the process dies.** Chosen. A Ctrl-C then ends a thread that holds the process after the count.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**An interrupt puts back nothing that a normal end leaves, and purba dies after Python finalizes.**

- **Each part leaves the process as a normal end leaves it.** `sys.modules` keeps each module that assertion loaded, and execution keeps its guard and its hooks.
- **purba's signal handlers stay until the process dies.** They stay after a normal end too.
- **The errors of the threads that the interrupted test left still print.** They print after the line of the test.

After an interrupt in a test, the parts act in this order:

1. Execution unwinds the test, so its `finally` runs.
2. Execution puts purba's signal handler back, if the test replaced it.
3. Execution takes the errors of the threads that the test left.
4. Reporting prints the line of the test, then the errors of its threads.
5. Dispatch hands on no further test, so each test left is an [unreached test](../../CONTEXT.md#unreached-test).
6. Reporting prints the count.
7. Python finalizes: it waits for each thread, runs `atexit`, and flushes `sys.stdout`.
8. purba dies by the signal.

- **A first interrupt during finalization cuts the wait for threads.** Python then runs `atexit` and flushes, and purba dies by the signal.
- **A second interrupt during finalization exits at once.** The `atexit` functions and the flush that are left do not run.

**Downside:**

- **A thread that a test leaves alive holds the process after the count.** The tester reads the count, and purba does not end.
- **A Ctrl-C that ends that wait makes a run that passed die by SIGINT.**
- **A second interrupt skips the flush of `sys.stdout`.** A line that a test printed to a pipe is lost.
- **A program that calls purba's `_main` and goes on keeps purba's signal handlers.** Its next Ctrl-C reaches purba's signal handler, not its own.

## Confirmation

No command checks this yet.
The map [Wayfinder: purba's interrupt handling, stopping the run and tearing down what it built](https://github.com/kalonji-tools/purba/issues/765) builds it, and ends with a test that sends each case to an installed `purba`.
````

| option | source |
|---|---|
| each part puts back what it changed in the process | this issue's Facts: "each part that holds what was built for a test must tear that down" |
| each part leaves the process as a normal end leaves it | code on main: [`execution/src/lib.rs` L232-L234](https://github.com/kalonji-tools/purba/blob/04ae25d/crates/execution/src/lib.rs#L232-L234), [`assertion/src/lib.rs` L184-L195](https://github.com/kalonji-tools/purba/blob/04ae25d/crates/assertion/src/lib.rs#L184-L195); the user's "yes" to Q1 |
| a signal after the run returns reaches Python's own signal handler, as today | code on main: the probe above |
| purba's signal handlers stay until the process dies | the user's "yes" to Q5 |

### When this issue closes

- **The map.** A line in Decisions so far.
- **The map's fog.** "The slices that build the destination's test" graduates into issues. [A Ctrl-C outside a test's call gives the next test raised, or vanishes](https://github.com/kalonji-tools/purba/issues/774) is unblocked, and becomes the first slice.

Assisted-by: Claude:claude-opus-5-5
