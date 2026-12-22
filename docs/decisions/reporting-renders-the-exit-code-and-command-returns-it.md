# Reporting renders the exit code, and command returns it

## Context and Problem Statement

A [run](../../CONTEXT.md#run) ends in an exit code, and in a count line for the [tester](../../CONTEXT.md#tester).
[A run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) gives each code.
Each of those codes asks whether a kind of [outcome](../../CONTEXT.md#outcome) or an error is present, and never asks how many there are.
So the code names the worst of the run, in the order that [A run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) gives.
Some part counts each outcome and each error, and some part turns that count into the code.

| fact | source |
|---|---|
| command starts a run, and reporting renders each outcome as data for an [integrator](../../CONTEXT.md#integrator) | [the landscape](../../LANDSCAPE.md#the-parts-and-their-dependencies) |
| purba hands the integrator an exit code and data | [the landscape](../../LANDSCAPE.md#the-context) |
| the parts diagram draws no arrow from command to execution, or from reporting to dispatch | [the landscape on `main` at `b58af6f`](https://github.com/kalonji-tools/purba/blob/b58af6f/LANDSCAPE.md#the-parts-and-their-dependencies) |
| a crate that names `purba_execution::Kind`, with only dispatch in its manifest, does not compile: `E0433` | [issuecomment-6316969184.md L99, L106](../evidence/reporting-renders-the-exit-code-and-command-returns-it/dispatch-crate-spec/issuecomment-6316969184.md) |

## Considered Options

- **Reporting returns the tally, and command maps it to the code.** Command then renders the outcomes for an integrator. The landscape says that reporting renders each outcome for an integrator.
- **The parts diagram gains an arrow from command to execution, and command counts.** Command then names the kind of an outcome.
- **Dispatch counts while it hands each test.** Reporting cannot name a type of dispatch, so it would count again for its count line.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md`

**Area:** reporting

**Reporting renders the exit code, and command returns it.**
`purba-errors` defines each kind, so a new kind and the rule that counts it change in one crate.
Command names no type of an outcome.

| question | answer |
|---|---|
| which part holds the rule that counts | no part: `Tally`, in `purba-errors`, the crate of the errors concern. It counts each test once, by its outcome, as blocked or as unreached, and each error once, by its kind |
| which part renders the count line and the exit code | reporting, from the tally that it adds while it prints each line |
| what `Report::line` and `Report::finish` return | `finish` returns the exit code: 0, 1, 2, 4 or 125. When the writer refuses a write, each way in that writes a line, and `finish`, return the error with the code of the run so far: 125 after an internal error, and 3 otherwise |
| what command does with the code | it returns the code to `_main`. For a refused write, it returns the error with that code, and `_main` returns the code |
| where it is drawn | the sequence of one run in [the landscape](../../LANDSCAPE.md#the-parts-and-their-dependencies), as `reporting -->> command: exit code 1` |

**Downside:**

- **The rule of the exit code lives in two places.** The exit-code record draws it, and reporting repeats it in `exit_code`. A change to one must change the other.

## Confirmation

`mise run test:rust` checks that a tally adds each kind, each blocked test and each error.
It checks that the exit code names the worst of the run.
It checks that the count line matches the lines that reporting prints.
It checks that reporting prints the lines of a run to the writer that command takes.
It checks that command returns the code.
It checks that command returns the write error when its writer refuses each write.

`mise run lint:wiring` checks that reporting answers command back along the arrow from command to reporting.

`mise run test:rust` checks that an internal error comes first, then an invocation error.
`mise run test:wheel` checks that `_main` returns 3 when stdout is closed, and when it is open only to read.
`mise run test:wheel` checks that `_main` returns 125 when stdout refuses a write after an internal error.
No command checks that `_main` returns 3 for a write that stdout refuses during a run with no internal error.

## Evidence

- **[dispatch-crate-spec](../evidence/reporting-renders-the-exit-code-and-command-returns-it/dispatch-crate-spec/).** The agent's spec on [Add purba-dispatch, which hands each test to one worker in-process](https://github.com/kalonji-tools/purba/issues/572), as it read on 2026-10-21. It checks each item against `main` at `503a1cb`, and its probe runs six mutants on Linux. A later comment replaces some of its lines, and each such line says so.
