# A test that selection refuses prints before any test runs

## Context and Problem Statement

[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) and [a test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) say which tests selection refuses.
[Reporting writes each line as execution hands it the test](reporting-writes-each-line-as-dispatch-hands-it-the-test.md#decision-outcome), and execution never takes a test that selection refuses.

| fact | source |
|---|---|
| `async def test_a` prints `unknown: no assert ran` and a `RuntimeWarning`, and `def test_c(x)` prints `raised: TypeError: …` | [issuecomment-6467653807.md L5, L8-L13, L17](../evidence/a-test-that-selection-refuses-prints-before-any-test-runs/uncallable-test-spec/issuecomment-6467653807.md), on the wheel from `main` at `0484ef3` |
| each function definition binds the name of the function | [Python's reference](https://docs.python.org/3/reference/executionmodel.html#binding-of-names) |
| selection orders the tests of a module, and its refused lines, by the first `def` of each name | [lib.rs L649-L655 at ca247088](../evidence/a-test-that-selection-refuses-prints-before-any-test-runs/selection-test-order-code/lib.rs#L649-L655) and [lib.rs L475 at ca247088](../evidence/a-test-that-selection-refuses-prints-before-any-test-runs/selection-test-order-code/lib.rs#L475) |
| execution never takes a test that selection refuses: command reports it before the run, and hands on only the modules that selection found | [`crates/command/src/lib.rs` L345-L376 at `210b709f`](https://github.com/kalonji-tools/purba/blob/210b709f/crates/command/src/lib.rs#L345-L376) |

## Considered Options

- **Each refused line prints at its place among the lines of the selected tests.** When a test above the refused test hangs or ends the process, the refused line never prints.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/LANDSCAPE.md`

**Area:** reporting

**A test that selection refuses prints before any test runs.**
Selection judges each test before any test runs.
The refused lines keep source order, and the lines of the selected tests follow them.

- **Selection judges the last `def` of a name at the top of the module.** When each `def` of the name sits under a statement, selection judges the last of them. Import binds the name to the last `def` that runs. The refused line keeps the place of the first `def`, as the line of a selected test does. Selection refuses a test whose name the module binds again after that first `def`, as [a test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) says.
- **A refused line names every reason that selection sees, except a reason that a suppression turns into a warning.** That warning prints under the line. A part names every error it finds, as [an error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) says. An `async def` with a `yield` names only that the test is async, because purba cannot call it either way.
- **A module does not load when selection refuses every test of it.**

**Downside:**

- **The lines do not follow the order of the file.** The line of a refused test prints above the line of a test that comes before it.
- **When selection refuses every test of a module, an error in its body does not show.** The module never loads.

## Confirmation

`mise run test:rust` checks which tests selection refuses, and the words of each reason, in `crates/selection/tests/select.rs`.
It checks in `crates/command/tests/run.rs` that the line of one refused async test prints before any test runs.
`mise run test:wheel` checks the line of that refused test, the count and the exit code on the installed `purba`.
It checks there that the lines of two tests that selection refuses keep source order.

## Evidence

- **[selection-test-order-code](../evidence/a-test-that-selection-refuses-prints-before-any-test-runs/selection-test-order-code/).** Selection's library module, which names the tests of a parsed module and refuses those that purba cannot call. It is the module at a commit that said in its comments which def selection judges.
- **[uncallable-test-spec](../evidence/a-test-that-selection-refuses-prints-before-any-test-runs/uncallable-test-spec/).** The agent's spec on [Selection takes an async test, a generator test and a test with an unfilled parameter as tests it can call](https://github.com/kalonji-tools/purba/issues/670), as it read on 2026-10-28. It replaces an earlier spec. It shows what the wheel from `main` at `0484ef3` prints for each test that purba cannot call, beside what purba prints after the change.
