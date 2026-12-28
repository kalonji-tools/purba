# An error stops only the work that depends on it

## Context and Problem Statement

[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) names each kind, and the part that first sees it.
It does not say what each kind stops.
A run that stops too much hides outcomes that the tester needs.
A run that stops too little runs tests on a wrong input.

| fact | source |
|---|---|
| pytest 9.0.3 runs no test when one module raises at import, and exits 2 | [issuecomment-6318260548.md L3, L23-L24, L30, L33](../evidence/an-error-stops-only-the-work-that-depends-on-it/pytest-error-probe/issuecomment-6318260548.md) |
| oxitest reported "every bad Target in the invocation … rather than only the first" | [oxitest's record of target validation](https://github.com/kalonji-tools/oxitest/blob/731c2b3f76c708125eb4984d9725652208f5ae81/docs/adr/0014-target-validation.md) |
| a check that stops at the first violation "would reintroduce the run-fix cycle per offender" | [oxitest's registrar](https://github.com/kalonji-tools/oxitest/blob/731c2b3f76c708125eb4984d9725652208f5ae81/python/tests/test_module_source_registrar.py#L546-L548) |
| on a wheel built from `9e35ee0d6d5913dae931ea8473e06a2478c87ffd`, a panic inside a test ends the run with exit 3, and no test prints a line | [issuecomment-6415193768.md L5, L9, L11](../evidence/an-error-stops-only-the-work-that-depends-on-it/defect-in-a-run-prototype/issuecomment-6415193768.md) |

## Considered Options

- **A run stops at the first failed test, as pytest's `-x` does.** It answers a different question: when to stop a run that works.
- **Every error stops the run, as pytest does for a module that raises at import.** One broken module hides the outcome of every other test.
- **A part names the first error, and stops.** The tester then fixes one error for each run, as oxitest's registrar found.
- **An internal error stops the run.** A panic inside one test costs the printed line of every test.
- **The rule is an invariant of the landscape.** [An invariant needs no design of its own](an-invariant-needs-no-design-of-its-own.md#decision-outcome) says that a rule that a concern states is not an invariant.

## Decision Outcome

**Reach:** `crates/**`

**Area:** errors

**An error stops only the work that depends on it.**
Every test that can still run gives its outcome, and no test runs on a wrong input.

| kind | it stops | for example |
|---|---|---|
| [invocation error](../../CONTEXT.md#invocation-error) | the run | a missing path, or a closed stdout that command sees at start |
| [project error](../../CONTEXT.md#project-error) | the tests that depend on it | a module that does not load blocks its tests, and a test that purba refuses to call blocks only itself |
| [internal error](../../CONTEXT.md#internal-error) | the work that depends on what failed | a panic inside a test stops that test, a panic in selection while it reads `test_b.py` stops the selection of `test_b.py`, so no test of it runs, and a panic in command or reporting stops the run |
| [outcome](../../CONTEXT.md#outcome) | nothing, unless purba killed the case [at its time limit](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) | a killed case blocks each later case of a stock that it had open, but for a `Shared` stock, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says |

- **An error shows in the earliest part that can see it.** No part does work outside the selection only to see an error sooner.
- **Before a part stops, it names every error that it finds.** Parsing is an exception: it names only one error in a file, as [parsing hands on no tree that ruff recovered](parsing-hands-on-no-tree-that-ruff-recovered.md#decision-outcome), [parsing refuses a module that opens a bracket inside 200 others](parsing-refuses-a-module-that-opens-a-bracket-inside-200-others.md#decision-outcome) and [parsing refuses a module whose chain of operators reaches 6,000](parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md#decision-outcome) say.
- **An async generator names only that it is async.** [A test that selection refuses prints before any test runs](a-test-that-selection-refuses-prints-before-any-test-runs.md#decision-outcome) says so.
- **The error of a file that does not parse shows, though the query selects no test in it.** Selection cannot know whether the file holds a selected test.
- **An error that no part sees before a write shows at the write that fails.** A full disk is one.

**Downside:**

- **The work that goes on after a panic trusts that the panic broke no state that another part reads.** The `UnwindSafe` bound of `catch_unwind` checks some of it. `AssertUnwindSafe` opts out of that check.
- **An invocation error that reporting finds discards every outcome of the run.** Each test ran, and the tester reads no outcome.
- **A tester who knows pytest expects a module that raises at import to stop the run.** purba runs every other module.
- **A runtime that puts a file that takes a write on fd 1 hides a closed stdout from purba.** macOS logs at each start of the free-threaded Python from python.org, because its `Python.app` lists an executable it does not hold. The log write opens a socket on the lowest free fd, which is then fd 1. purba writes its lines into that socket.

## Confirmation

`mise run test:rust` checks that command stops the run before any test when it takes an error in place of stdout.
`mise run test:rust` checks that the other tests run when selection refuses a test.
`mise run test:rust` checks that the error of a module that does not parse shows, though the module holds no test.

`mise run test:rust` checks that a panic while a module loads blocks the tests of that module.
`mise run test:wheel` checks that a panic inside a test stops only that test, on the installed `purba`.
On the `fault` wheel, `mise run test:wheel` checks that a panic in the parse or in selection gives the module an internal error, so no test runs.
It checks that a panic in the rewrite gives the module an internal error after the line of each test that selection refuses.
It checks that the error blocks each test that selection hands on.
No command checks the rest of this record.

[A blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome) says what each test that an error blocks prints.

## Evidence

- **[pytest-error-probe](../evidence/an-error-stops-only-the-work-that-depends-on-it/pytest-error-probe/).** The agent's probe on [Does purba refuse each error at the earliest part that can see it?](https://github.com/kalonji-tools/purba/issues/608), as it read on 2026-10-21. It runs pytest 9.0.3 on Linux on `test_run.py`, which holds four tests, and on `test_load.py`, which raises at import. It shows what pytest prints, and the exit code of each run.
- **[defect-in-a-run-prototype](../evidence/an-error-stops-only-the-work-that-depends-on-it/defect-in-a-run-prototype/).** The agent's answers of round 1 on [How does a test cause a defect inside purba during a run?](https://github.com/kalonji-tools/purba/issues/657), as they read on 2026-10-26. A prototype ran on wheels built from `9e35ee0`. It gives the line and the exit code of seven faults in a plain test, and of five in one that catches `BaseException`. Two answers say when a line prints, and that a new issue designs the hand-off to reporting.
