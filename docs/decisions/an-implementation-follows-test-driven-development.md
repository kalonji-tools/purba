# An implementation follows test-driven development

## Context and Problem Statement

purba's tests followed the code they test.
When purba took this decision, every `bats` test on `main` came after its script.
No file asked for another order.

A test written after the code passes against what the code does, not against what the change meant.
The reviewer reads such a test once it exists, and cannot steer it.

[A change is specified before it is built](a-change-is-specified-before-it-is-built.md) puts the implementation plan before the implementation.
It does not say how an author builds it.

## Considered Options

- **TDD for every implementation.** A record or a prose change has no test that a runner executes, so no test can fail first.

The proof of the order was weighed separately.

- **The order of the commits.** It shows an order and no failure.

So was a gate.

- **A gate that reads the changed paths.** It checks that a push came first, and not what that push showed.

## Decision Outcome

**Reach:** [implementation plan](../../CONTEXT.md#implementation-plan) [pull request](../../CONTEXT.md#pull-request) `scripts/**` `.github/scripts/**` `*.rs` `/AGENTS.md` `.github/workflows/ci.yml`

**Area:** workflow

**An implementation follows test-driven development (TDD) wherever a runner executes the change.**
That is shell under `scripts/` or `.github/scripts/`, which `bats` runs, and Rust in purba's crates, which `cargo test` runs.
A cargo script holds the tests of what it reads, beside the `bats` tests of its refusals.
A change to prose or to configuration owes no test of its own.
The test of a gate covers the configuration that the gate reads.
Kent Beck's [Canon TDD](https://newsletter.kentbeck.com/p/canon-tdd) defines the cycle.

**The [implementation plan](../../CONTEXT.md#implementation-plan) holds the test list, and says why each case fails today.**

| case | fails today because |
|---|---|
| refuses a package that two manifests declare | the script reads one manifest |
| names both files in the refusal | no refusal exists |

**The author sees the test fail before the code follows.**
The author runs the test on the code before the change, and sees it fail for the reason that the implementation plan gives.
The author posts that run on the pull request as a [probe](../../CONTEXT.md#probe): its command, its head and its output.
The author then pushes the test alone, and the code after it.
No step waits for the CI run of that push.

The head that holds only the test outlives a reduction of the commits, because each head that a force push replaced keeps its commits.
No gate proves the order.

**A local run proves the failure on one operating system and one Python.**
A change whose behaviour differs by platform says so in its implementation plan.
The code also waits for a [test critique](../../CONTEXT.md#test-critique), as [a test critique reads a change's tests before its code is pushed](a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md#decision-outcome) decides.

**A change with no new behaviour proves its coverage first.**
The plan names the test that covers the code.
Where no test does, the first push adds a [characterization test](https://michaelfeathers.silvrback.com/characterization-testing) that passes against the old code.
The change then keeps that test green.
The plan says whether its first push fails or passes.
A test that a finding of the test critique asks for may pass too, in any change, as [a test that a finding asks for may pass before the code, when the change keeps what it checks, and then fails under a mutant](a-test-that-a-finding-asks-for-may-pass-before-the-code.md#decision-outcome) decides.

**Downside:**

- **Nothing refuses a skipped test.** Only the reviewer reads the history, and a reviewer who does not look finds nothing.
- **A local run proves less than CI.** CI runs the test on each platform in its matrix, and the probe on one.
- **Whether a change adds behaviour is a judgement.** A change the author calls a refactor owes a pass instead of a failure.
- **The proof stays on GitHub.** `main` holds only what merged, so only the pull request shows the probe and the head that holds only the test.
- **Configuration that no gate reads owes no test.** A wrong value there waits for the change that first reads it.

## Confirmation

No command decides any of this, and none is planned.

| step | what shows it |
|---|---|
| the test list came first | the implementation plan in the body of the pull request |
| the test failed first | a probe on the pull request whose output shows the test fail |
| the probe ran the test alone | the head of the probe holds only the test, and the code follows it |

A head still on the pull request shows in its list of commits.
This query lists up to 100 commits below each head that a force push replaced:

```
gh api graphql -f query='{repository(owner:"kalonji-tools",name:"purba"){pullRequest(number:<n>){timelineItems(first:50,itemTypes:[HEAD_REF_FORCE_PUSHED_EVENT]){nodes{... on HeadRefForcePushedEvent{beforeCommit{history(first:100){nodes{oid messageHeadline}}}}}}}}}'
```

[`AGENTS.md`](../../AGENTS.md) carries this rule to an agent before it acts.
