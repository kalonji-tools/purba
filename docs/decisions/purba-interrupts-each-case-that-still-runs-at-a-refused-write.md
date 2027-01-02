# purba interrupts each case that still runs at a refused write

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets one [zygote](../../CONTEXT.md#zygote) fork up to N [cases](../../CONTEXT.md#case) of its module at once.
So the run can meet a refused write while cases still run.
No title on `main` says what purba does then to the cases that still run.
That is a judgement.

| fact | source |
|---|---|
| a refused write stops the run at once, and purba exits 3, or 125 when the run met an internal error | [the record of reporting, L55 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md?plain=1#L55) |
| a check says that command runs no test after a refused write | [the record of reporting, L67 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md?plain=1#L67) |
| after a first interrupt, no test starts, and the test that runs stops and runs its `finally`, unless it holds the interrupt back | [the interrupt record, L51-L52 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L51-L52) |
| a second interrupt skips the cleanup left, and leaves built what that cleanup would tear down | [the interrupt record, L57, L70 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L57-L70) |
| purba stops a test that runs past a time limit; without one, a test that hangs while nobody sends an interrupt keeps the run alive | [the record of the time limit, L32-L33 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L32-L33) |

## Considered Options

- **Each case that still runs at a refused write goes on to its end.** A case that hangs then holds purba until the time limit stops the case.
- **purba ends each case that still runs at a refused write at once, as a second interrupt does.** The cleanup of the case does not run, so the case leaves built what the cleanup tears down.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, interrupt handling

**purba interrupts each case that still runs at a refused write, as a first interrupt does.**
A case that hangs stops and runs its cleanup, unless it holds the interrupt back.

- **purba starts no test, and exits 3, or 125 when the run met an internal error.** So the run stops as soon as each case stops. [Reporting writes each line as execution hands it the test](reporting-writes-each-line-as-dispatch-hands-it-the-test.md#decision-outcome) stops the run at once, and names this exception.

**Downside:**

- **A case that holds the interrupt back runs on after a refused write.** It runs until it returns, or until the time limit stops it.

## Confirmation

`mise run test:wheel` checks in `tests/cases_at_once.bats` that a refused write interrupts each case that runs side by side.
It checks there that each one runs its cleanup, and that no test starts.
It checks there that purba exits 3, or 125 after an internal error.
It checks there that a refused write also interrupts each case of a run that ignores SIGINT.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts this rule in the module `run` of execution.
[A first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome) says how a first interrupt reaches each case, and this record follows it.

[Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809) decided this record.

## Evidence

- **[next-test-answers](../evidence/purba-interrupts-each-case-that-still-runs-at-a-refused-write/next-test-answers/).** The agent's table of the answers on [Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809), as it read on 2026-12-27. Its row D5 holds the decision of this record. Two marks at its end say that post passes 1 and 2 found breaches in it.
- **[next-test-decision](../evidence/purba-interrupts-each-case-that-still-runs-at-a-refused-write/next-test-decision/).** The agent's spec on [Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809), as it read on 2026-12-27. It reads `main` at `cad75910`. A mark at its end says that post pass 1 found breaches in it.
