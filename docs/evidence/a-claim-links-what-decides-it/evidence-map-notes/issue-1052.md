## Destination

A spec states each rule about the evidence that an agent's claims and tests carry, and each rule names the record that holds it.
The tests include the review an agent makes of a change's tests while its red run waits.
The map ends when the spec is agreed and the tasks that write the records and their `AGENTS.md` lines are filed.

## Notes

**Domain.** A report of the agent's sessions from 2026-11-02 to 2026-11-17 found the person correcting the same gaps by hand.
A claim in a spec or a resolution was posted with no probe behind it, and a count later showed it false.
A behaviour of purba was probed on a script that imitates it, not on a wheel built from `main`.
A form was decided before blind raters scored it.
A concept that purba borrows was defined in the agent's own words, not its source's.
[`AGENTS.md`](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/AGENTS.md) holds no line for any of these.
[Its L71](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/AGENTS.md#L71) asks for the primary source only in a comment in the tree.

[An implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/docs/decisions/an-implementation-follows-test-driven-development.md#decision-outcome) makes the author push the test alone and wait for its run to fail.
The red run proves only that the test fails. Nothing reads the tests for gaps, for redundancy, or for the layer they test at.
purba tests in five layers: Rust unit tests, the tests under `crates/*/tests`, the `bats` tests of its scripts, the tests inside each cargo script, and the end-to-end tests on the wheel.
[Which practices do the sources of software testing hold for a good automated test, in any language, and how strong is the evidence for each?](https://github.com/kalonji-tools/purba/issues/954) collected the practices.
[Does mutation testing carry forward, and what does a survivor oblige?](https://github.com/kalonji-tools/purba/issues/66) measured cargo-mutants on oxitest, and no part of purba uses it.

**Skills every session should consult.** `/grilling` and `/domain-modeling`, and `/research` for a research issue. purba keeps its terms in `CONTEXT.md` and its records in `docs/decisions/`.

### Settled at charting

- **The map ends at a spec,** with the build tasks filed. It writes no record.
- **A rule enters only when a record can hold it.** An agent acts on it, and no command refuses its breach. [What belongs in `AGENTS.md`](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/AGENTS.md#what-belongs-in-this-file) sets these terms.
- **A wheel built from `main` is one kind of probe.** The question about a claim decides it, not an issue of its own.
- **How the person runs the agent stays out of purba.** It is a personal practice, not a project decision.
- **The map takes the review of a change's tests while its red run waits.** The person added it on 2026-11-17, after the first issues were filed. Why a red run fails is a claim, so the review shares this map.

### Standing preferences

- Refer to every map and issue by its **name**, never a bare number.
- Read the frontier from the `wayfinder:` labels and the native `blocked_by` edges.
- The person reads in pictures. Each grilling round leads with diagrams, and keeps prose for the recommendation.

## Decisions so far

<!-- one line per closed issue -->

- [Which tools measure the gaps and the redundancy of a test suite in Rust, in bats and in Python, and what does each cost a run?](https://github.com/kalonji-tools/purba/issues/1058#issuecomment-6951936884): a tool finds code that no test reaches in each layer. Only the Rust crates have a tool, cargo-mutants, for a change that no test notices, and on purba it needs three settings. No tool measures redundancy: two tests that reach the same lines can check different things. Coverage misses each line that a forked child runs. [`research/test-review-tools.md`](https://github.com/kalonji-tools/purba/blob/e4cc37cf0ca827df468f9ecc295627bce94a3ee8/research/test-review-tools.md) holds the measures and their costs.
- [What does a claim in a spec or a resolution carry, so that its reader can check it?](https://github.com/kalonji-tools/purba/issues/1053#issuecomment-6953460757): each claim that an agent posts in an issue, a design spec, a pull request body, a post pass or a record links what decides it. That is a line at a commit, or a probe that shows its command, its head and its output. A probe of purba runs on a wheel built from a named commit. A claim that no probe can decide says that it is unmeasured. The rule goes in a new record, in three lines of `AGENTS.md`, in the terms Claim and Probe in `CONTEXT.md`, and in the comment of `.template.md`.
- [Where does a writer cite the primary source of a concept that purba borrows?](https://github.com/kalonji-tools/purba/issues/1054#issuecomment-6953665506): the record that adopts the concept cites its originator in its `| fact | source |` table, or labels another source `secondary`. It says where purba departs from that source, and why, and `CONTEXT.md` keeps the meaning and links nothing. A concept that no record adopts is cited in the spec of the change that adds it. The rule is one more section of the claim record and one more line of `AGENTS.md`.
- [When does a choice between the forms of a design go to blind raters before it is decided?](https://github.com/kalonji-tools/purba/issues/1055#issuecomment-6954006519): an answer that picks or changes a form that a tester writes in a test, or reads in a run's report, owes a blind rating first. A fresh agent ports a real test from the rules sheet alone, and three fresh agents score each form beside pytest and oxitest, blind to which form is new. The answer links the scores, and the person decides. The rule goes in a new record, in one line of `AGENTS.md`, and in the terms Form and Blind rating in `CONTEXT.md`.
- [What does an agent judge in a change's tests while its red run waits, and in which layers?](https://github.com/kalonji-tools/purba/issues/1059#issuecomment-6954555526): a context that did not write the tests reads them against the spec, the test list, the red run's log and the records that the change names, in every layer that can see the behaviour. It judges a missing case, a repeat in the same layer, a wrong layer and a wrong reason, and four practices of the survey. No tool runs, because the code is not written yet. The rule goes in a new record, in a file of steps under `docs/agents/`, in one line of `AGENTS.md`, and in the term Layer in `CONTEXT.md`.
- [What does the review of a change's tests post, and does the code wait for it?](https://github.com/kalonji-tools/purba/issues/1061#issuecomment-6954780528): the review posts one comment on the pull request, in the shape of the post pass's comment, even when it finds nothing. The code waits for the run of the tests and that comment. The author acts on each finding first, and pushes an added or moved test alone for a new red run, or writes the finding under "What you must decide". A later push of tests owes a new review only for a case that nobody asked for. The rule goes in the record, the file of steps and the `AGENTS.md` line of the answer above.
- [What is the review of a change's tests called?](https://github.com/kalonji-tools/purba/issues/1062#issuecomment-6954959500): a test critique. `CONTEXT.md` defines it as a read of a change's tests, by a context that did not write them, before the code is pushed, and avoids the terms Run and Case in it. Its steps go in `docs/agents/test-critique.md`. It has no `_Avoid_` line, because the gate would rewrite every "review"; the record says in prose that it is never a review, a pass or a run.
- [Does the post pass judge each claim that a change posts in its pull request body and its spec?](https://github.com/kalonji-tools/purba/issues/1064#issuecomment-6955930962): yes, in a new step 5 that a fresh context runs beside steps 3 and 4. It reads the pull request body and the design spec, and checks that each claim links what decides it, that a probe names its head, and that its command counts what the claim says. It runs no probe again. The author rewrites a breach in the body, and marks a frozen spec with a pointer and a line under "What you must decide". The claim record keeps its glossary words, so it is on every pull request. The rule goes in one more section of the claim record and in step 5 of `docs/agents/post-pass.md`.
- [Does each record get its fact and source table and the source of its borrowed concepts now, or when it is next rewritten?](https://github.com/kalonji-tools/purba/issues/1065#issuecomment-6956259715): when it is next rewritten, one row at a time. A change that rewrites a record adds a row for each line of its diff that states a fact, even a reworded one. A fact whose source is lost is traced through `git log -S`, or its row says `unmeasured`, and its number stays frozen. No task adds the sources of Cockburn's and Meszaros's concepts now: the next change that rewrites their terms cites them in its spec. The rule is one more sentence of the claim record.

## Not yet specified

<!-- in-scope questions not yet sharp enough to be an issue -->

## Out of scope

- **Reduce the commits before the review.** [`AGENTS.md` L44](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/AGENTS.md#L44) reduces them only once the reviewer is satisfied.
- **An agent that answers a grilling question for the person.** [The person owns the Decision Outcome](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/docs/decisions/the-person-owns-the-decision-outcome.md).
- **Run the hooks before a commit.** prek refuses the breach at the commit.
- **A `Signed-off-by:` trailer.** [`AGENTS.md` L49](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/AGENTS.md#L49) already forbids it.
- **A design that leans on pytest.** [A test module imports no other test framework](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/docs/decisions/a-test-module-imports-no-other-test-framework.md), and [a stand-in enters a test as an argument](https://github.com/kalonji-tools/purba/blob/f785b36ee6927b1ddd0c217c8cc778c30e4e1794/docs/decisions/a-stand-in-enters-a-test-as-an-argument.md) weighed pytest's `MonkeyPatch` and refused it.
- **A gate that refuses a claim with nothing behind it.** This map writes rules that an agent acts on, and no command refuses their breach, as "Settled at charting" says. A gate is a later effort.
- **A mutation run once the code lands.** The test critique of this map runs while the red run waits. cargo-mutants reaches only the Rust crates, one layer of five, and [no change on `main` runs it](https://github.com/kalonji-tools/purba/issues/113#issuecomment-5969335745).

Assisted-by: Claude:claude-opus-5-5









