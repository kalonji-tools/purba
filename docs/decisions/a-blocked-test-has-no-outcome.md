# A blocked test has no outcome

## Context and Problem Statement

[An error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) says what each kind of error stops.
It does not say what a test that an error blocks prints, or how the count counts it.
A module that does not load blocks each of its tests, so one cause can count once for each test.

| fact | source |
|---|---|
| a module that raises while it loads gives its error to the first test, and `did not load` to each later test | [`run.rs`](https://github.com/kalonji-tools/purba/blob/e2e3c70/crates/execution/tests/run.rs#L102-L127) |
| each of the seven surveyed runners shows a module that fails to load as one item, and names none of its tests | [test-runner-failures.md L53-L67 at 56d78a28](../evidence/a-blocked-test-has-no-outcome/runner-failure-survey/test-runner-failures.md) |
| selection selects a module's tests from the parse, before assertion loads the module | [`command`](https://github.com/kalonji-tools/purba/blob/e2e3c70/crates/command/src/lib.rs#L62-L73) |
| rustc's `ErrorGuaranteed` proves that rustc emitted the error, and cargo cuts an error that "does not add any new information" | [error-propagation.md L163-L168 at 0c906fa2](../evidence/a-blocked-test-has-no-outcome/error-propagation-survey/error-propagation.md#how-a-kind-reaches-the-boundary) |

## Considered Options

- **Each test carries the error.** One cause shows once for each test. The count counts it each time.
- **One error, and its tests print nothing, as the surveyed runners do.** The tester no longer reads one line for each test, and does not see what the error cost.
- **Each test that an error blocks has the outcome `unknown`.** Its line tells the tester to fix the test, and the fix is where the error is.
- **Each test that an error blocks prints as `stopped`.** The word reads as an interruption from outside the tester's code, such as Ctrl-C.
- **A test whose own error blocks it prints as blocked, and names that error.** `blocked` then sends the tester to the test on one line, and to a fix outside the test on another.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md`

**Area:** errors

**A blocked test has no outcome.**

- **A test that an error outside the test blocks prints as [blocked](../../CONTEXT.md#blocked-test), and names what blocked it.** Selection already knows each test that the error cost, except a test whose case takes a stock that an earlier case changed or left unchecked. [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) holds the changed stock, and [fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md#decision-outcome) holds the stock left unchecked. A `Shared` stock that did not start for an earlier case blocks each later case that takes it, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.
- **A test whose own error blocks it prints that error, and counts as blocked.** Its line says that the fix is in the test.
- **The error shows once.**
- **The rule holds for every error that blocks a test, whatever its kind.**
- **The count of cases holds every selected test.** A blocked test has a column of its own, so the columns add up to the count.
- **The count of errors counts each cause once, separate from the count of cases.** An error that blocks no test counts too.
- **A blocked test does not change the exit code.** The error that blocked it sets the code.
- **A case that purba killed at its time limit blocks each later case of a stock that it had open, and gives no error.** Its outcome, `timed out`, sets the code. [At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) holds the kill. A `Shared` stock is an exception, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.

Reporting chooses the words of this shape:

```
test_b.py project error: ValueError: x
    at test_b.py:1
test_b.py::test_one blocked: test_b.py did not load
test_b.py::test_two blocked: test_b.py did not load
2 cases: 2 blocked; 1 project error
```

A module's process that ends after a test of it ran blocks each later test that did not start. [purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) says how a later test that runs by then ends. When tests of the module are left, one line of the module names that end, unless the line of that test names it:

```
test_c.py::test_one raised: ValueError: x
test_c.py project error: the module's process died by SIGKILL
test_c.py::test_two blocked: the module's process died by SIGKILL
2 cases: 1 raised, 1 blocked; 1 project error
```

**Downside:**

- **The blocked column can count more tests than the `blocked` lines show.** It also counts each test whose line names the kind of an error.
- **A module of many tests prints a blocked line for each.** The surveyed runners print one line.

## Confirmation

`mise run test:rust` checks the lines and the count when a module does not load, and when a test's own error blocks it.
`mise run test:wheel` checks them on the installed `purba`, with the `at` line under the project error. [A load that raised names the top-level line where it stopped, and the frame that raised](a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md#decision-outcome) decides that line.
On the `fault` wheel, `mise run test:wheel` checks that a test that a panic stops counts as blocked.

## Evidence

- **[runner-failure-survey](../evidence/a-blocked-test-has-no-outcome/runner-failure-survey/).** A survey of which failures the users of seven test runners meet, and which of them purba can meet. It counted issues in each runner's tracker, read its source, ran small suites that fail, and read oxitest's fix history.
- **[error-propagation-survey](../evidence/a-blocked-test-has-no-outcome/error-propagation-survey/).** A survey of how tools with several stages carry an error from the stage that finds it to the person. It read each tool's source at a release tag, and ran most of the tools on small inputs that fail.
