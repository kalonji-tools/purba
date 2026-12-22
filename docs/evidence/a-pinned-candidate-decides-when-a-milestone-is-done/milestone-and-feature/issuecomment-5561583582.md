## Answer

**There are two units, not one — and the long-lived unit is literally a GitHub milestone.**

```
                    ┌── feature (PR) ──┐
main ──┬────────────┤   feature (PR)   ├──── milestone branch ────► main
       │            └── feature (PR) ──┘              ▲
       │                                     candidate migration
       │                                     decides done
       │
       └── standalone feature ── PR ──► main
```

### The units

- **Milestone** — the long-lived unit, carried by GitHub's **native milestone object**. The collision is adopted rather than avoided: the native object already means "a named set of issues that closes when they close", and it holds the issue set, the pinned candidate and the agreed scope with no convention to remember and nothing invisible to the UI. ⚠️ **The cost is that milestones can never be used for releases.** A competing word (`campaign`, `arc`, `track`) was rejected — it needs a glossary entry, is invisible in the tracker UI, and leaves a permanent risk that someone opens a real GitHub milestone beside it. This is the same collision class that removed `tollens` in #2 and the words `tier`, `layer`, `inprocess` in `kalonji-tools/oxitest#2162`.
- **Feature** — merges into **the milestone branch**, never into `main`, by normal PR. It carries **no candidate of its own**. Firing the candidate rule per feature makes it ceremony.
- **Standalone feature** — merges directly into `main` by normal PR. No candidate, no long-lived branch.

**Only the milestone carries a candidate.** Inner features are gated by review and by the milestone's committed scope.

### The standalone carve-out is defined by necessity, not by category

A standalone feature is one **whose absence makes purba unusable as a command** — `--version`, `--help`, the exit-code contract. A category list ("CLI surface", "reporting") grows, and the features the distillation filter removed walk back in through it. A necessity test does not grow and is answerable per feature without a judge.

The carve-out is not empty, and there is a rule that generates it: **a candidate exercises the test-authoring surface and never the operator surface.** A third-party suite calls `fixture`, `parametrize`, `raises`; it never reads `--help`, asserts on an exit code, or looks at colour. [Inventory oxitest's feature surface](https://github.com/kalonji-tools/purba/issues/4) measured the size of that blind spot: 7 CLI subcommands, 39 flags, 31 config keys — and the complete third-party invocation across both corpora was `oxitest -v --serial --cov --cov-report none`. **Four flags of thirty-nine. One subcommand of seven.**

⚠️ **The failure report breaks the two-lane model.** It is the runner's most important output and **no clean migration can ever render it** — a clean migration means nothing failed. oxitest filed diagnostics defects repeatedly and a green migration would have caught none of them. **Fix: a milestone whose candidate is a deliberately broken pinned suite**, with the expected failure output as the agreed result. This keeps the report inside the gated lane rather than exiling the runner's most important output to the ungated one.

### Scope is set by TDD, not by a written target

The original recommendation — commit the scope up front as upstream paths and nodeids — **was refused and is superseded.** The end state cannot be enumerated in advance. Its replacement is not prose either:

1. **Task one — pin the candidate** to a tag or commit.
2. **Task two — commit the desired migrated suite.** It fails completely; purba does not exist yet.
3. **Build until it is green.**

Writing the migrated test files is an act a developer can perform; describing them in prose is not. Three properties follow:

- **The diff becomes the input, not the output.** The file diff against the pin is *written* at task two, before any purba code exists. The thing measured at the end is the thing specified at the start.
- **The API is designed at its use-site.** You write `@purba.fixture` before it exists, so its shape is decided by what the suite needs. Emergent architecture is the map's first-listed diagnosis of oxitest; this is the direct counter.
- **Scope stops being authorable as prose.** You cannot write a vague desired state, only test files. Whatever you wrote is the scope, exactly.

⚠️ **Guardrail: the desired-state suite must be a bijection with upstream's tests, by name.** You author both sides now, so without this you could write around purba's weak spots and silently drop the hard tests. Expression is free to change; **coverage is not.**

**Full migration of the candidate is not required.** A milestone scopes to part of a candidate, and that is the concession that makes the up-front cost bearable.

**The out-list is superseded.** Its membership is now *computed*: upstream tests with no counterpart in the desired-state suite **are** the exclusions. Only the reason and the intent label are authored — and the label vocabulary belongs to [Define what "migrated cleanly" means](https://github.com/kalonji-tools/purba/issues/5), not here. A bijection check cannot forget an entry; an authored list can.

### Where the artifacts live

The desired-state suite lives in a **pinned fork of the candidate**, referenced by commit from the milestone. Licence stays clean, the diff against the pin is native `git diff`, and purba's repository stays free of third-party product code — which this map's destination requires anyway.

### Approval

- **The human approves, always** — never a model. This is the map's stated diagnosis of oxitest: the model acting as jury, judge and executioner.
- **The approval is against the committed scope, never against the code.** A human reviewing a 6,720-line diff is the failure this map was chartered to escape; a human reviewing what was committed at branch point is one page.
- ⚠️ **The approval happens at task two, on the desired-state suite — not at the end, on the result.** Under TDD the end state is mechanical: the committed suite is green or it is not. The judgement lives where it is cheap, and by the time the suite is green there is nothing left to have an opinion about.

This overlaps [Decide the comprehension gates and branching model](https://github.com/kalonji-tools/purba/issues/8), which owns the general form.

### Scope shifts

The cap is **per direction**, because widening, shrinking and reshaping are three different moves and one counter treats ambition and retreat identically. **The invariant is the bijection count, not the code.**

| move | meaning | cap |
|---|---|---|
| **widen** | add upstream tests to the desired state | **none** — ambition should cost nothing |
| **reshape** | change how the desired state is expressed, at constant coverage | **none** — this is design discovery, and it is the whole point of TDD |
| **shrink** | remove upstream tests from the desired state | **two** — beyond that, the premise is in question |

⚠️ An earlier recommendation capped *redefinition* at one. **It is superseded** — under TDD, a test telling you the API is wrong is the mechanism working, and capping the response would hobble the method being adopted. Reshaping at constant coverage is free.

### Running the candidate: no cross-repo trigger

A cross-repo trigger was considered and rejected. `workflow_dispatch` and `repository_dispatch` fire a run in another repository but **return nothing** — the conclusion must be polled through the Actions API, and it needs a token with rights on that repository. Reusable workflows (`uses: owner/repo/.github/workflows/x.yml@ref`) *do* return a result that gates the calling job, but the target must declare `on: workflow_call`. **A third-party candidate you do not control will have neither.**

**Check the candidate out at its pin inside purba's own workflow, install purba, run the suite.** Pass or fail is then a native job result. `pytest-rs` runs exactly this shape — 44 upstream projects pinned to tags, executed in its own CI, scored on every push ([Study pytest-rs as prior art](https://github.com/kalonji-tools/purba/issues/12)).

⚠️ This also buys **a control leg that the candidate's own CI could never give**: run the pinned suite under vanilla pytest first, then under purba, in the same job. Deciding whether a test is invalid under the execution model — rather than broken by purba — then becomes mechanical instead of asserted.

### Deliberately not decided here

- **The intent-label vocabulary for exclusions** → [Define what "migrated cleanly" means](https://github.com/kalonji-tools/purba/issues/5), now unblocked by this ticket.
- **The general form of the comprehension gate** → [Decide the comprehension gates and branching model](https://github.com/kalonji-tools/purba/issues/8).
- **The candidate-runner harness** — matrix shape, where pinned forks are hosted, where the score is recorded. A separate ticket; it needs a scaffold to exist first.
