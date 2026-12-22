# A pinned candidate decides when a milestone is done

## Context and Problem Statement

purba holds no product code yet.
Nothing says when a [milestone](../../CONTEXT.md#milestone) is done.
A feature list says what to build, and not whether purba runs real tests honestly.
A third-party suite can say both, if a commit pins its tests before the build starts.
The decision that a milestone is done must not rest on a verdict that cannot decide, or on a reviewer who reads finished code.

| fact | source |
|---|---|
| the whole third-party invocation in oxitest's two corpora used 4 of 39 flags and 1 of 7 subcommands | [issuecomment-5560504787.md L148, L166, L253](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/oxitest-surface-inventory/issuecomment-5560504787.md) |
| a clean migration cannot render a failure report, because nothing failed | [issuecomment-5561583582.md L29](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/milestone-and-feature/issuecomment-5561583582.md) |
| three oxitest gates rested on a predicate that cannot decide: they refused branches, found no defect, or gated nothing | [issuecomment-5570527130.md L7-L13](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/migrated-cleanly/issuecomment-5570527130.md) |
| 770 of 859 merged oxitest pull requests drew no review event | [issuecomment-5589479943.md L5, L11](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/gates-and-branching/issuecomment-5589479943.md) |
| oxitest's benchmark workflow measured nothing, and its run stayed green | [issuecomment-5591870546.md L7-L11, L31](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/milestone-shapes/issuecomment-5591870546.md) |
| the honest-outcome scenario compares the outcome of each test by name | [the landscape](../../LANDSCAPE.md#the-driver-scenarios) |
| the coverage mark and the harness that runs a candidate are out of scope until the landscape is drawn | [issue-463.md L52, L54](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/landscape-map/issue-463.md) |

## Considered Options

- **A verdict at the end that the migration is clean.** "Clean" decides nothing, and a reviewer then reads the finished code.
- **Total coverage, where a test may split or merge upstream tests.** It needs a coverage mark that has no design.
  The honest-outcome scenario also compares by name.

## Decision Outcome

**Reach:** `/LANDSCAPE.md` `/CONTEXT.md`

**Area:** design

**A milestone is done when the signal that its shape declares holds.**
The person reads one suite, the desired-state suite, and never the finished code.

| step | act |
|---|---|
| task one | pin the [candidate](../../CONTEXT.md#candidate) to a commit, and declare the shape |
| task two | commit the [desired-state suite](../../CONTEXT.md#desired-state-suite), and for a performance milestone also its plan. The person approves it before the build, and never against purba's code |
| then | build until the signal holds |

| shape | signal |
|---|---|
| additive | the desired-state suite passes |
| failure report | each failure of a deliberately broken candidate matches its agreed expected output |
| replacing | the suite passes, and the set of upstream names it holds does not change |
| performance | a measurement meets the plan that task two commits |

- **Each upstream name has a migrated test, an excluded test, or no test.** A migrated test keeps the upstream name.
  An excluded test keeps the name, and carries `skip_if` or a [known failure](../../CONTEXT.md#known-failure) with a reason.
  The list of names with no test is computed, never written.
- **The candidate's product source stays as it was at the pin.** A migration that needs a source change shows a wrong candidate or a defect in purba.
- **A change after task two that widens or reshapes the suite is free.** A change that shrinks it goes back to the person for approval.
- **An issue of a milestone carries no candidate.** Its review and the approved suite gate it.
- **A change that purba needs to work as a command carries no candidate either.** Such a change adds `--version`, `--help` or the exit code.
  A candidate's tests reach purba through what a test can use, such as a fixture, and never through the command's flags or exit code.

**Downside:**

- **A milestone pays for its whole desired-state suite before any code.** A milestone that takes part of a candidate keeps that cost bearable.
- **No test splits or merges an upstream test.** A large upstream test stays one test.
- **purba never uses a GitHub milestone for a release.** The milestone object carries the candidate instead.
- **The flags and the exit code of the command have no candidate.** Review alone gates them.
- **A performance milestone cannot open without a plan.** The plan comes before any measurement.

## Confirmation

No command checks this yet, because no candidate is pinned.
A later map designs the harness that runs a candidate.
A gate can decide one rule: `git diff` between the pin and the last commit that holds the desired-state suite prints nothing for the product source.

[The landscape](../../LANDSCAPE.md#the-driver-scenarios) states the honest-outcome and legible-result scenarios.
A desired-state suite feeds each one.
[purba ranks an honest outcome first](purba-ranks-an-honest-outcome-first.md#decision-outcome) holds why.
The walking skeleton is the first to run a scenario.

## Evidence

- **[oxitest-surface-inventory](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/oxitest-surface-inventory/).** The first of three parts of the inventory on [Inventory oxitest's feature surface](https://github.com/kalonji-tools/purba/issues/4), as it read on 2026-09-06. It counts the subcommands and flags of oxitest's CLI, and finds one command line that a third party runs. It sits under the login of the person, on a day when agents shared that login.
- **[milestone-and-feature](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/milestone-and-feature/).** The resolution of [Distinguish a milestone from a feature](https://github.com/kalonji-tools/purba/issues/16), as it read on 2026-09-06. It finds that no clean migration can render the failure report, since a clean migration means that nothing failed. It sits under the login of the person, on a day when agents shared that login.
- **[migrated-cleanly](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/migrated-cleanly/).** The resolution of [Define what "migrated cleanly" means](https://github.com/kalonji-tools/purba/issues/5), as it read on 2026-09-07. It removes the word, and names three oxitest gates whose predicates cannot decide, and what each cost. It sits under the login of the person, on a day when agents shared that login.
- **[gates-and-branching](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/gates-and-branching/).** The resolution of [Decide the comprehension gates and branching model](https://github.com/kalonji-tools/purba/issues/8), as it read on 2026-09-08. It measures oxitest's 859 merged pull requests, and finds that 770 of them drew no review event. It sits under the login of the person, and itself says that agents shared that login.
- **[milestone-shapes](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/milestone-shapes/).** The resolution of [Decide the milestone shapes and their completion signals](https://github.com/kalonji-tools/purba/issues/19), as it read on 2026-09-08. It shows that oxitest's benchmark workflow measured nothing, and that it cannot fail on a regression. It sits under the login of the person, on a day when agents shared that login.
- **[landscape-map](../evidence/a-pinned-candidate-decides-when-a-milestone-is-done/landscape-map/).** The agent's body of the map [Wayfinder: purba's landscape, drawn and ranked](https://github.com/kalonji-tools/purba/issues/463), as it read on 2026-10-12. It puts each design in depth out of scope, the candidate-runner harness and the upstream-coverage mark among them. GitHub's edit history gave this version, because the body changed seven times after the record cited it.
