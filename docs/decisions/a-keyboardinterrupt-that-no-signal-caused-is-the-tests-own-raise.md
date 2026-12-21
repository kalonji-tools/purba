# A KeyboardInterrupt that no signal caused is the test's own raise

## Context and Problem Statement

[An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) says what an [interrupt](../../CONTEXT.md#interrupt) stops.
No record says whether a `KeyboardInterrupt` that a test raises with no signal stops the run.

| fact | source |
|---|---|
| a terminal's Ctrl-C, `raise KeyboardInterrupt`, `os.kill(os.getpid(), SIGINT)`, `signal.raise_signal` and `_thread.interrupt_main()` each give the line `raised: KeyboardInterrupt:` today | [signal-delivery.md L14 at 20b90a1a](../evidence/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise/signal-delivery-study/signal-delivery.md#answer) |
| a signal handler of purba's own tells a signal from a raise, and `os.kill` of its own process, `raise_signal` and `interrupt_main` reach it as signals | [signal-delivery.md L179 at 20b90a1a](../evidence/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise/signal-delivery-study/signal-delivery.md) |
| `_thread.interrupt_main()` simulates "the effect of a signal arriving in the main thread", SIGINT unless told another, and does nothing when Python handles no such signal | [CPython's `_thread.rst`](https://github.com/python/cpython/blob/v3.15.2/Doc/library/_thread.rst?plain=1#L61-L72) |
| pytest re-raises a `KeyboardInterrupt` from a test, unless `--pdb` is set | [pytest's `runner.py`](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/runner.py#L263-L267) |
| unittest re-raises a `KeyboardInterrupt` from a test | [CPython's `case.py`](https://github.com/python/cpython/blob/v3.15.2/Lib/unittest/case.py#L59-L60) |

## Considered Options

- **A `KeyboardInterrupt` that no signal caused stops the run, as in pytest and unittest.** A test of code that lets a `KeyboardInterrupt` escape then hides each later test.
- **purba stops the run on an interrupt that a test sends to its own process, even when the parent's ignore or mask holds it.** The parent asked for the ignore or the mask.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** interrupt handling

**A `KeyboardInterrupt` that no signal caused is the test's own raise.**
Execution sees a raise, and no signal.

- **A test whose call raises it, with no signal during the call, has the [outcome](../../CONTEXT.md#outcome) `raised`.** The next test runs.
- **A subclass of `KeyboardInterrupt` counts the same.** The line names the subclass.
- **A module whose load raises it with no signal is a [project error](../../CONTEXT.md#project-error).** Each of its tests is a [blocked test](../../CONTEXT.md#blocked-test).
- **An interrupt that a test sends to its own process stops the run, unless the parent's ignore or mask holds it.** A call to `_thread.interrupt_main()` simulates a SIGINT, so it is an interrupt too. Each reaches purba's signal handler as a terminal's Ctrl-C does. A test that gives the signal its default action ends its own process alone, and is `raised`.
- **A `KeyboardInterrupt` from a thread is a thread's exception.** [A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) holds its kind.

```
test_a.py::test_one raised: KeyboardInterrupt:
test_a.py::test_two passed
2 cases: 1 passed, 1 raised
```

**Downside:**

- **A tester who knows pytest expects the run to stop.** pytest ends its session on a `KeyboardInterrupt` from a test.
- **A Ctrl-C that a signal handler of the test turns into a `KeyboardInterrupt` gives the test the outcome `raised`.** purba's signal handler never sees the signal.
- **A test that sends its own process SIGINT stops the run, unless the parent's ignore or mask holds it.** The run also goes on when the test gives SIGINT its default action. A test of a program's Ctrl-C path must install its own signal handler for its call, or signal a child process. A held signal does not arrive during the call, so the test can pass, as it does without purba.

## Confirmation

`mise run test:rust` checks that purba keeps no signal after a bare raise, and that a SIGINT that a test sends stops the run.
`mise run test:wheel` checks that a test that raises `KeyboardInterrupt` with no signal is `raised`, and that the next test runs.
It checks that a test that sets `SIG_DFL` and sends itself an interrupt signal is `raised`, and that the next test runs.

## Evidence

- **[signal-delivery-study](../evidence/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise/signal-delivery-study/).** A study of how a Ctrl-C or other signal reaches a test that purba runs from Rust. It read the CPython and PyO3 sources, and sent signals to a purba wheel on CPython 3.12 and 3.14. Its Windows part rests on documents and source alone.
