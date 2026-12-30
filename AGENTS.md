# Instructions for an agent

Each line below is an instruction that no command enforces.
A rule that a command refuses is not here, because the command names the breach when it fires.
Each line links the file that states its rule, and the section of a record that holds it.

## Before you take an issue

- When nobody names the next issue of a map, take a research first, then a prototype or a grilling, then a task, as its `wayfinder:` label names it. Break a tie by the order of the map. ([the type of an issue ranks it in its map: a research, then a prototype or a grilling, then a task](docs/decisions/the-type-of-an-issue-ranks-it-in-its-map.md#decision-outcome))
- Do not implement an issue whose type is not set, unless the change is a [repair](CONTEXT.md#repair). Read the type with `gh issue view <n> --json issueType`. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Comment on the issue that you take it. Where it has no type and the change is no repair, propose its spec in a comment, and tag a maintainer there. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Set the type only after the person who decides agrees to the spec. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Read the spec against the tree, and narrow it where the tree moved. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Post the answer to a question as its spec. The record is its implementation. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))

## When you write on an issue

- Rewrite an issue with no type in place. ([an artifact is rewritten until its direction is agreed](docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md#decision-outcome))
- On an issue with a type, fix only a typo or a wrong filename. Replace anything else in this order. ([an artifact is rewritten until its direction is agreed](docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md#decision-outcome))
  1. Post the replacement. Say in it what the old text held and why that was wrong.
  2. Copy its URL.
  3. Mark the old text with that URL.
  4. Minimize the old comment when all of it is replaced.
- Narrow an issue, and never change the question it asks. Close a replaced question as `not_planned` with its answer, and open a new issue that links back to it. ([an artifact is rewritten until its direction is agreed](docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md#decision-outcome))
- File a defect when you find it, and give it one label and its blockers. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome), [triage](CONTEXT.md#triage))
- Land a rule somebody acts on in a tracked file before its issue closes. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Before an answer picks or changes a form that a tester writes or reads, have it rated blind. ([a form that a tester meets is rated blind before it is decided](docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome))
- In the spec of a blind rating, put one criterion first, and name each criterion that the rating adds. Where the seven criteria apply, also name the case of criterion 3 and the behaviour of criterion 6. ([a blind rating shows each form's strong and weak points on the criteria its spec names, and ranks no form](docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md#decision-outcome))

## When you prototype, research or do a task

- Post the findings of a research to its issue. ([the branch of a research, a prototype or a task goes when its map closes](docs/decisions/a-prototypes-branch-goes-when-its-map-closes.md#decision-outcome))
- Push a prototype to `proto/<issue>-<slug>`. A research or a task may push a branch of the same form. ([the branch of a research, a prototype or a task goes when its map closes](docs/decisions/a-prototypes-branch-goes-when-its-map-closes.md#decision-outcome))
- When you close a map, or an issue with no map, delete the branch of each issue in it. First post the name and the tip SHA of each branch on the map, or on the issue with no map. ([the branch of a research, a prototype or a task goes when its map closes](docs/decisions/a-prototypes-branch-goes-when-its-map-closes.md#decision-outcome))

## When you open a pull request

- Open it as a draft, and write the implementation plan before the implementation. Where no runner executes the change, or where it adds no behaviour and a test already covers its code, write the plan when the draft opens, and say that it follows the implementation. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Write the implementation plan in the body, under the headings of [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md). ([a register belongs to one location](docs/decisions/a-register-belongs-to-one-location.md#decision-outcome))
- Where a runner executes the change, follow TDD: put the test list in the plan, say why each case fails today, run the test on the code before the change until it fails for that reason, post that run as a probe, and push the test alone before the code. Wait for no CI run. For a change with no new behaviour, instead name in the plan the test that covers the code, or, where none does, push a characterization test first, and say in the plan whether the first push fails or passes. ([an implementation follows test-driven development](docs/decisions/an-implementation-follows-test-driven-development.md#decision-outcome))
- Once the probe posts, run the [test critique](docs/agents/test-critique.md) in a context that did not write the tests, and post it as a comment. Push the code only after the probe and the critique post. Act on each finding first, or write it under "What you must decide". ([a test critique reads a change's tests before its code is pushed](docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md#decision-outcome))
- Where a test that a finding asks for checks a behaviour that the change keeps, it may pass on the code before the change. Then post in its probe a mutant of that behaviour: its diff, and the run that fails. ([a test that a finding asks for may pass before the code, when the change keeps what it checks, and then fails under a mutant](docs/decisions/a-test-that-a-finding-asks-for-may-pass-before-the-code.md#decision-outcome))
- Answer one issue with one pull request. ([one pull request answers one issue](docs/decisions/one-pull-request-answers-one-issue.md#decision-outcome))
- Before you mark the pull request ready, run the [post pass](docs/agents/post-pass.md), and post it as a comment. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Find the tasks you may run with `mise tasks ls`. ([`.config/tasks.toml`](.config/tasks.toml))

## When you add a tool

- Put its configuration in the first location the pinned tool reads with no flag and no environment variable: `.config/`, then `pyproject.toml`, then the root. Put the configuration of a Rust tool that reads `.cargo/` under `.cargo/`. ([configuration takes the first location its tool reads](docs/decisions/configuration-takes-the-first-location-its-tool-reads.md#decision-outcome))

## During the review

- After you mark a pull request ready, watch it for review, and act on each round before anyone asks. ([the agent that marks a pull request ready watches it](docs/decisions/the-agent-that-marks-a-pull-request-ready-watches-it.md#decision-outcome))
- Make a change asked for in review as a new commit. Rewrite the branch only to follow `main`. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- After a review round that changes the patch, or that changes the records that `mise run list:records` names, post a new [post pass](docs/agents/post-pass.md) before you ask for the next review, if you wrote a commit of the round. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- Reduce the commits only once the reviewer is satisfied. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome))
- When you reduce a pull request Dependabot opened, rewrite each subject in the form its record shows. ([Dependabot proposes each newer action](docs/decisions/dependabot-proposes-each-newer-action.md#decision-outcome))

## In every commit

- Never write a `Signed-off-by:` trailer, and never run `mise run sign-off`. ([liability is recorded from the act that makes it true](docs/decisions/liability-is-recorded-from-the-act-that-makes-it-true.md#decision-outcome), [`.config/tasks.toml`](.config/tasks.toml))
- Write an `Assisted-by: AGENT:MODEL` trailer, and no session address. ([a commit message outlives its review](docs/decisions/a-commit-outlives-its-review.md#decision-outcome))
- Write a body only for a sentence that must outlive the review and that no other location carries. ([a commit message outlives its review](docs/decisions/a-commit-outlives-its-review.md#decision-outcome))
- Never name the position of a commit in a planned series. ([a commit message outlives its review](docs/decisions/a-commit-outlives-its-review.md#decision-outcome))
- In a commit that rewrites a record, say what was wrong before and why, unless the diff shows it. ([a commit message outlives its review](docs/decisions/a-commit-outlives-its-review.md#decision-outcome))
- Check that the number in the subject names the issue the change answers. ([a commit message outlives its review](docs/decisions/a-commit-outlives-its-review.md#confirmation))

## When you write a record

- Put the answer to a new question in a new record. A question is new when no title on `main` answers it. ([a new question gets a new record](docs/decisions/a-new-question-gets-a-new-record.md#decision-outcome))
- Replace the text of a record. Never annotate it. ([a decision record is rewritten, not amended](docs/decisions/a-record-is-rewritten-not-amended.md#decision-outcome))
- Leave the Decision Outcome to the person. You may draft it. ([the person owns the Decision Outcome](docs/decisions/the-person-owns-the-decision-outcome.md#decision-outcome))
- Define no word in a record. A word that is specific to purba goes in `CONTEXT.md`. ([a term belongs to the glossary](docs/decisions/a-term-belongs-to-the-glossary.md#decision-outcome))
- When you add an `_Avoid_` line to `CONTEXT.md`, add each form of the word to `[tool.typos]` in `pyproject.toml`. ([the glossary stays open, and a gate rewrites each word it avoids](docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md#decision-outcome))
- Write a figure in a record as a fence GitHub renders: `mermaid` for a diagram or a plot, `math` for a formula. ([a figure in a record is a fence GitHub renders](docs/decisions/a-figure-in-a-record-is-a-fence-github-renders.md#decision-outcome))
- Name the role, not the kind of entity, unless the kind is what the line decides. ([a record names the role, not the kind of entity, unless the kind is what it decides](docs/decisions/a-record-names-the-role-not-the-kind-of-entity.md#decision-outcome))
- Rewrite a record when an issue it waits on closes, and remove the link to that issue. ([a decision record is rewritten, not amended](docs/decisions/a-record-is-rewritten-not-amended.md#decision-outcome), [`.template.md`](docs/decisions/.template.md))

## In anything you write

- Write the minimum that conveys the point. Leave out what your session left behind. ([an artifact holds the minimum that conveys its point](docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md#decision-outcome))
- Outside a tracked file, write `issue`, never `ticket`. ([issue](CONTEXT.md#issue), [the glossary stays open, and a gate rewrites each word it avoids](docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md#decision-outcome))
- Write a comment in the tree only for what no other location carries. Cite the primary source, never an issue number. ([an unpublished comment carries what no other location carries](docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md#decision-outcome))
- Link each claim to what decides it: a line at a commit, or a probe that shows its command, its head and its output. ([a claim links what decides it](docs/decisions/a-claim-links-what-decides-it.md#decision-outcome))
- Probe purba on a wheel built from a named commit, never on a script that imitates it. ([a claim links what decides it](docs/decisions/a-claim-links-what-decides-it.md#decision-outcome))
- Where no probe can run, say that the claim is unmeasured. Say that a judgement is one. ([a claim links what decides it](docs/decisions/a-claim-links-what-decides-it.md#decision-outcome))
- Cite the originator of a concept that purba borrows in the record that adopts it, or label the source `secondary`. Say where purba departs from it, and why. ([a claim links what decides it](docs/decisions/a-claim-links-what-decides-it.md#decision-outcome))
- Before you post a design spec or a pull request body, or add rows to a record, run the [claim walk](docs/agents/claim-walk.md) on the draft. ([the author runs a claim walk on its own draft before it posts it](docs/decisions/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it.md#decision-outcome))

## After the merge

- Post a debrief on the pull request when the merged change differs from its implementation plan. Never edit the merged description. ([a change is specified before it is built](docs/decisions/a-change-is-specified-before-it-is-built.md#decision-outcome), [an artifact is rewritten until its direction is agreed](docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md#decision-outcome))

## What belongs in this file

This section is the register of this file, and [a register belongs to one location](docs/decisions/a-register-belongs-to-one-location.md#confirmation) names it.

A line belongs here when all three are true.

1. An agent acts on it.
2. A tracked file on `main` states it, and the line links that file, down to the section of a record.
3. No command refuses a breach of it.

A line leaves when a gate takes its rule, or when its source changes.
Nothing describes the repository here, because an overview does not help an agent act. ([Is there prior art for splitting agent-facing from human-facing artifacts?](https://github.com/kalonji-tools/purba/issues/70))
