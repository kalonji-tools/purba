# The outcome asks for the next reading

## Context and Problem Statement

purba reads a later [expectation](../../CONTEXT.md#expectation) of a [case](../../CONTEXT.md#case) again, alone, before it decides the [outcome](../../CONTEXT.md#outcome).
[A test that does not repeat is a breach of its case](a-test-that-does-not-repeat-is-a-breach-of-its-case.md#decision-outcome) adds up to six more runs, and each one depends on the one before it.
No title on `main` says which code picks the next [reading](../../CONTEXT.md#reading).

| fact | source |
|---|---|
| `zygote.rs` asks for each [replay](../../CONTEXT.md#replay) and holds the rules that end the replays | [`zygote.rs` L546-L599 at `dc065418`](https://github.com/kalonji-tools/purba/blob/dc065418/crates/execution/src/zygote.rs?plain=1#L546-L599) |
| `order.rs` decides the outcome once, after the last replay | [`zygote.rs` L461-L469 at `dc065418`](https://github.com/kalonji-tools/purba/blob/dc065418/crates/execution/src/zygote.rs?plain=1#L461-L469), [`order.rs` L314 at `dc065418`](https://github.com/kalonji-tools/purba/blob/dc065418/crates/execution/src/order.rs?plain=1#L314) |
| the test's process forks a process for each expectation that it reads alone, and purba's process asks for each replay | [`issuecomment-8163126728.md` L64-L65](../evidence/the-outcome-asks-for-the-next-reading/jobs-review/issuecomment-8163126728.md) |
| three raters scored blind how surely a mistake shows by itself: 3.00 (3 3 3) with the rules in the module `outcome`, and 3.00 (3 3 3) with the rules in the loop | [`means.txt` L4-L5 at `4a03d08c`](../evidence/the-outcome-asks-for-the-next-reading/layout-rating/means.txt) |
| on how few places a change touches, they gave the loop 3.33 (3 3 4), and the module `outcome` 3.00 (3 3 3) | [`means.txt` L4-L5 at `4a03d08c`](../evidence/the-outcome-asks-for-the-next-reading/layout-rating/means.txt) |
| with the rules in the module `outcome`, one mistake passed each old test: the next expectation came from the count of the readings | [`rater-1.md` L80, L108 at `4a03d08c`](../evidence/the-outcome-asks-for-the-next-reading/layout-rating/rater-1.md) |
| with the rules in the module `outcome`, another mistake made a test that never ended | [`rater-1.md` L97 at `4a03d08c`](../evidence/the-outcome-asks-for-the-next-reading/layout-rating/rater-1.md) |

## Considered Options

- **`zygote.rs` picks each replay, and `order.rs` decides the outcome at the end, as at `dc065418`.** The rules then sit in two files. The extra runs of `not-repeatable` add rules to both files.

## Decision Outcome

**Reach:** `crates/**`

**Area:** execution

**The outcome asks for the next reading.**
From what purba knows of a case, the module `outcome` names the reading that it needs next, or gives the outcome.

- **The loop makes the reading, and gives the module what came back.** That is a verdict, a line beside the outcome, an error, or an [interrupt](../../CONTEXT.md#interrupt). It is also a refused fork, a wait that took the process, what the time limit did to a process, or its end.
- **The rules that end the readings sit in that module.** Such a rule is that no reading follows a refused fork.
- **A line beside the outcome says itself whether it ends the readings.** [A line beside an outcome travels whole](a-line-beside-an-outcome-travels-whole.md#decision-outcome) holds that rule.
- **The extra runs of `not-repeatable` are such readings too.**
- **A test of that module starts no process.**

[purba waits in one loop, and the guard holds the clock](purba-waits-in-one-loop-and-the-guard-holds-the-clock.md#decision-outcome) holds the loop.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) names the modules.

**Downside:**

- **purba keeps two ways to read an expectation alone.** The test's process still forks a process for each expectation that it reads alone, because no other process holds what the expectation reads.
- **That the rules belong in one module is a judgement.** The blind rating puts no form ahead on how surely a mistake shows. It puts the loop ahead on how few places a change touches.
- **The module works out from what came back which expectation is next.** In the rating, a mistake there passed each old test.
- **A mistake in that module can make a run that never ends.** In the rating, one did, on a case with one expectation.

## Confirmation

`mise run test:rust` runs these tests in `crates/execution/src/outcome.rs`. None of them starts a process:

- `a_replay_is_asked_only_when_no_step_above_the_facts_decides` gives the module an error, an interrupt and the end of the module's process.
- `the_next_expectation_comes_after_the_last_that_was_read` gives it a case whose first replay reads the third expectation.
- `a_case_with_one_expectation_asks_for_no_reading` gives it a case that needs no replay.
- `an_internal_error_of_a_replay_beats_an_interrupt_and_an_interrupt_drops_each_verdict` gives it an internal error and an interrupt at once, and then the interrupt alone.
- `each_case_ends_within_six_extra_runs_and_keeps_its_outcome_when_one_reads_otherwise` gives it each sequence of verdicts that a replay and six extra runs of `not-repeatable` can give.
- `each_end_of_an_extra_run_ends_the_readings_with_its_line` gives it each end of an extra run, such as a refused fork, an interrupt and an undo that raises.
- `a_case_that_an_earlier_step_decides_gets_no_extra_run` gives it a case that raised and one with an unexpected warning. It also gives it one whose own process could not fork, and one with a suppressed fault, which gets an extra run.

In `crates/execution/src/run.rs`, each test whose name starts with `a_replay_that_` sends the frames of a replay, and checks what its case or the next one gives.

The compiler refuses a loop that never gives anything back to the module.

No command refuses a rule that ends the readings outside the module. The reviewer looks for one.

[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decided this record.

## Evidence

- **[jobs-review](../evidence/the-outcome-asks-for-the-next-reading/jobs-review/).** The agent's answer on [Where does each job of execution on `main` reach into another, and what has that cost?](https://github.com/kalonji-tools/purba/issues/1827), as it read on 2026-12-29. It reads the source at `c565c0bb`, the commits and the diffs of the prototypes. Nothing ran for it.
- **[layout-rating](../evidence/the-outcome-asks-for-the-next-reading/layout-rating/).** The means of a blind rating of 2026-12-29, and what one of its three raters wrote. The raters were fresh agents of one model. Each one changed small Rust programs that stand for the forms. `key.tsv` joins the letters to the forms. The rest is in `proto/1785/layouts` of the branch `proto/1785-shape`, at `4a03d08c`.
