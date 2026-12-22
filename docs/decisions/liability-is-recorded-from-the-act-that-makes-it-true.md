# Liability is recorded from the act that makes it true

## Context and Problem Statement

A commit can be written by an agent, and nothing prevents that.
A person is answerable for it.

`main` records that answerability inconsistently, and the inconsistency is an ambiguity rather than a simple absence.

| | |
|---|---|
| commits carrying a `Signed-off-by:` trailer | 3 |
| the first commit without one | `6d88f99`, which created the sign-off workflow |
| commits from `6d88f99` until this decision | unsigned, and their answerability lives on their pull requests |

A reader cannot tell an unsigned commit from one signed by a mechanism that leaves no trace.

The obvious command makes this worse.
`git log --grep='Signed-off-by'` returns 4 against a true 3, because one commit body discusses the trailer in prose.
Only `git log --format='%(trailers:key=Signed-off-by)'` parses trailers.

purba is public and accepts pull requests from forks.
An outside contributor is therefore a reader this decision serves now, and not one it may serve later.

**Answerability is not one thing.**
Four of the five statements below are events, and the fifth is a standing role.

| liability | answers | attaches to | fixed or changing |
|---|---|---|---|
| origin | may this be submitted at all | a contribution | fixed at authorship |
| authorship | who or what wrote it | a commit | fixed |
| review | who read it and judged it sound | a change | fixed at review |
| acceptance | who let it onto `main` | a merge | fixed at merge |
| stewardship | who answers for this code now | a path | changes |

Stewardship never belongs in a commit.
A commit is immutable and an owner changes, so a commit that names an owner records a fact with an expiry date.
`.github/CODEOWNERS` holds it, and [a location inherits its readers](a-location-inherits-its-readers.md) holds the same shape for readers.

**Acceptance had no home, and the obvious one is already occupied.**
Git carries an author and a committer.
The agent is truthfully both, because it writes the change and it makes the commit.
A rebase merge overwrites the committer with whoever merged, so it stores one true fact and destroys another.
No signature is available as a third place: GitHub does not sign what a rebase merge replays.

| fact | source |
|---|---|
| a pull request from a fork gives the workflow a read-only token | [issuecomment-5713494711.md L10-L17](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/sign-off-arms-prototype/issuecomment-5713494711.md) |
| on such a pull request GitHub refuses the push of the sign job, and `maintainer_can_modify` does not change that; purba measured both | [issuecomment-5713708511.md L36, L39](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/sign-off-arms-prototype/issuecomment-5713708511.md) |
| the sign job amends every commit that a pull request adds, and an amended commit is a new commit object | [issue-106.md L25](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/forgery-question/issue-106.md) |
| GitHub's documentation says that Rebase and Merge adds commits without commit signature verification | [About merge methods on GitHub, "Rebasing and merging your commits"](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/about-merge-methods-on-github#rebasing-and-merging-your-commits) |
| a signature proves that an entity holds a key, and the agent can use a key that sits unprotected where the agent runs | [issue-106.md L29](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/forgery-question/issue-106.md) |

## Considered Options

- **Keep answerability only at the approval.** It does not survive a clone, and the mechanism fails on a pull request from a fork, which is the path an outside contributor uses.
- **Treat the committer field as the acceptance record.** The field already states who made the commit, and a design that depends on a merge overwriting it is a coincidence rather than a mechanism.
- **Two human approvals, one on a deployment environment and one on the pull request.** A push that leaves the tree unchanged does not dismiss a review. One approval is therefore enough, and the second act records nothing the first does not.
- **Squash merge, to gain control of the commit message.** It works, and the ruleset permits a linear history under squash, so this is refused on cost rather than on feasibility. It destroys the commit granularity that [a commit message outlives its review](a-commit-outlives-its-review.md) exists to protect.
- **Git notes.** A default clone does not fetch notes, so the record fails at the one thing it exists to do.
- **A file mapping each unsigned commit to its pull request and approver.** It is a second authored home for a fact GitHub already holds, and it grows for as long as the repository does.
- **Name only a code owner.** A pull request that touches no path in `.github/CODEOWNERS` has no code owner. The ruleset then lets it merge on one approval with write access, so the trailer would name nobody.
- **Trust the association GitHub writes on each review.** GitHub writes `MEMBER` for every member of the organisation, with write access or without it.

## Decision Outcome

**Reach:** [commit message](../../CONTEXT.md#commit-message) `.github/CODEOWNERS` `.github/workflows/sign.yml` `.github/workflows/commits.yml` `.github/scripts/standing-approver.sh` `.github/scripts/carry-verdicts.sh` `.github/scripts/write-acceptance-trailer.sh` `.github/scripts/ask-for-sign-off.sh` `scripts/check-origin.sh` `scripts/check-replayable.sh` `scripts/sign-branch.sh` `/CONTRIBUTING.md` `/AGENTS.md` `.github/scripts/check-run.sh` `scripts/accept-one-commit.sh`

**Area:** workflow

**Each liability is written from the act that makes it true.**
It is written where that act can still be read once the pull request is gone.
Every option that lost asks one party to certify something it cannot know, or stores a fact in a field that means something else.

| liability | written by | at | into |
|---|---|---|---|
| origin | the contributor | as the commit is made, or once the reviewer is satisfied | `Signed-off-by:` |
| authorship | the agent | the moment the commit is made | the author field and `Assisted-by:` |
| acceptance | a workflow, from the approval of a person whose account has write access | once `CI` is green and that person's approval stands | an `Accepted-by:` trailer on every commit |
| stewardship | the code owner | whenever ownership changes | `.github/CODEOWNERS` |

**The contributor writes the origin trailer, and no workflow writes one.**
A machine cannot hold a right to submit anything, so a machine never makes this statement.
`git commit -s` takes the name and address from the configured identity, which makes checking that identity the contributor's first task rather than their last.

**One exception, and it is a repository setting rather than a file.**
`web_commit_signoff_required` is on, so GitHub writes the trailer into a commit made in its web interface and names the account that made it.
The person is told before they commit, so the act is still theirs and the machine only transcribes it.
GitHub documents that the setting reaches every commit made there. The merge commit that brings a branch current is made there and carries no trailer.
purba is the only repository in this organisation with the setting on, and a reader who audits files alone cannot see it.

**A workflow writes the acceptance trailer, and no person writes one.**
It is derived from the review approval, and a trailer the branch already carried is replaced rather than kept.
What reaches `main` cannot disagree with the approval it reports.
It is written after the approval, because acceptance is not true before then.

A push that leaves the tree unchanged does not dismiss a review, so one approval is enough and recording it does not cost a second.
It is written into every commit the pull request adds, and never into the head alone.
A commit without the trailer is a commit from before this decision.
A reader who has to tell those two apart is back at the problem stated above.

**An approval from a bot never stands as the acceptance.**

**The committer field is not the acceptance record.**
The agent is truthfully the author and the committer, because it writes the change and it makes the commit.
A rebase merge overwrites the committer with whoever merged, and a design that depends on that would store one true fact and destroy another.

**Four eras sit on `main`, and only the fourth carries both statements.**

| commits | carry |
|---|---|
| before `6d88f99` | a `Signed-off-by:` trailer naming the code owner, written by the agent |
| from `6d88f99` until acceptance was recorded | nothing, and their answerability lives on their pull requests |
| from acceptance until the origin check | `Accepted-by:` from the approval |
| after the origin check | `Signed-off-by:` from the contributor, and `Accepted-by:` from the approval |

`main` refuses a non-fast-forward push and admits no bypass actor, so no era before the fourth can be repaired, and each is recorded instead.

The first era is the one to read carefully.
Its three trailers were written by the agent and they name the code owner, so they certify a right the writer could not hold.
That is the failure this decision exists to stop, and it is why the fourth era is not simply a return to the first.

**Downside:**

- **A contribution from a fork costs a manual step.** Such a pull request gives the workflow a read-only token. GitHub refuses the push. The flag `maintainer_can_modify` does not change that. purba measured each of those three, and reasoned none.

  A gate finishing starts the same workflow from `main`, where the token is this repository's own. There the `sign` job skips the fork by its own `if:`.

  A maintainer therefore applies an outside contribution to a branch here before it merges. The mechanism covers it. The cost is an act rather than a gap.
- **A person with write access who is no code owner can stand as the acceptance.** When that approval is the newest from a person with write access, the trailer names that person. The ruleset still needs the code owner's approval, unless the pull request touches no path the code owner holds.
- **Nothing separates a person from an agent holding that person's credentials.** An approval on a deployment environment was the one act an agent could not perform, and this decision removes it. Whoever gives an agent access to their credentials is answerable for what the agent does with them. No check replaces that, and the Confirmation section grades the row `none` and implies nothing else.
- **The mechanism prevents commit signing.** It rewrites every commit that the pull request adds. An amended commit is a new commit object. A signature a contributor made does not survive it. The job holds no key, so nothing signs again.

  GitHub breaks it a second time at the merge. GitHub's documentation says that Rebase and Merge adds commits without commit signature verification.

  A signature would not separate a person from their agent in any case. It proves that an [entity](../../CONTEXT.md#entity) holds a key. The agent can use a key that sits unprotected where the agent runs. [purba records delegation and does not prevent it](purba-records-delegation-and-does-not-prevent-it.md) decides what follows from that.

## Confirmation

| check | strength |
|---|---|
| the commits a pull request adds carry a `Signed-off-by:` trailer naming an address | strong, the `sign` job refuses the branch before it rewrites anything |
| the trailer is parsed and not matched as text | strong, `scripts/check-origin.sh` reads the trailer rather than the message |
| the origin trailer was written by a person and not by their agent | **none**, and nothing stops an agent running the command that adds it |
| `Accepted-by:` names an account with write access that approved the pull request | strong, and measured: the job replaces a trailer that names anyone else, so a branch cannot carry one in. `scripts/test/standing-approver.bats` checks that a later approval from an account without write access does not stand |
| an approval from a bot never stands as the acceptance | strong, `.github/scripts/standing-approver.sh` drops each review from a bot before it reads the approvals. `scripts/test/standing-approver.bats` checks that a newer approval from a bot does not stand over an older one from a person |
| the approval survives the push that records it | strong, and measured: a push that leaves the tree unchanged does not dismiss a review |
| the rewrite leaves the content of the branch untouched | strong, `scripts/check-replayable.sh` refuses a branch whose replay changes the tree, and the `sign` job runs it before it rewrites |
| the commits a pull request adds hold no merge commit | strong, `scripts/check-origin.sh` refuses each one, and the `sign` job runs it before it rewrites |
| the acceptance trailer reaches `main` | strong, and measured: three commits of three reached `main` carrying it, from one approval |
| a person is distinguishable from their agent | **none, and no mechanism reachable here can make it**, because the agent runs where the credentials live |
| a change under `/.github/`, `/scripts/`, `/.config/` or `/.cargo/` reaches the code owner | strong, `.github/CODEOWNERS` names each of them, and the ruleset requires the code owner's review |
| a change to a file elsewhere that a gate reads, such as `prek.toml` or `.editorconfig`, reaches the code owner | none, and no check compares `.github/CODEOWNERS` with the files that a gate reads |
| a pull request from a fork never reaches the checkout in the `sign` job | strong, and measured on `workflow_run`. The `sign` job runs only on `workflow_run`, when a gate finishes. On `workflow_run` its `if:` skipped a pull request from a fork, once for each of `Quality`, `Build` and `Scripts`. On `pull_request`, the `fork` job refuses the pull request |
| the `sign` job reads the verdict of a gate only from a job that ran on a runner, in a run of the gate's workflow file, on `pull_request`, on the branch of the pull request, or from `purba-sign` | strong, `scripts/test/check-run.bats` checks each source of a verdict, and each claim of the token that GitHub signs for the gate's run, which [A gate's job counts only by a token that GitHub signed for its run](a-gate-counts-only-by-a-token-github-signed-for-its-run.md) names |
| a run that a finished gate starts leaves no failed check run on the head of `main` when its pull request closed before its gate finished, or when a rule refuses the branch | strong. The job's `if:` skips the closed pull request, as it skips a fork. `scripts/test/write-acceptance-trailer.bats` checks that the script writes a failed `Sign-off` for a refused branch and exits 0 |
| the contributor read what they signed | none, and no check can make it |

The two origin rows are checked by the `sign` job, which stops before it rewrites anything.
An advisory check reports the same rule on every push, and it is deliberately not a required one.

This job pushes its own rewrite.
GitHub creates the pull request runs on the head it writes, and concludes them `action_required` with no jobs.
A context reported by an ordinary job is absent there, and no event arrives to report it again.
That was measured rather than reasoned.
If the pull request merges at that head, GitHub concludes each of those runs `failure`.

A trailer is written into a commit message, and a commit message is not in the tree.
That alone does not keep the content: the replay flattens a merge commit, and the changes made in that merge are lost.
So the job refuses a branch whose replay changes the content.
The rewrite leaves the content of the branch untouched, because nothing it admits can change it.

This job carries each verdict forward on that basis.

```mermaid
flowchart TD
  trees{"the tree at the head it writes equals the tree at the head it replaced?"}
  trees -- "no, the two trees differ" --> nothing["this job carries nothing"]
  trees -- yes --> conclusion{"the conclusion of each context on the head it replaced"}
  conclusion -- "success or failure: of the fixed set GitHub draws a conclusion from, the two that answer for the tree" --> again["reports the same conclusion again on the new head"]
  conclusion -- "any other member, which reports what happened to the run" --> absent["names the conclusion it refused, and leaves the context absent"]
  absent --> stops["each time this job starts again on that head, it finds no verdict there and stops"]
  stops --> reopen["the gates run on the rewritten head once somebody closes the pull request and reopens it"]
```

Before it rewrites anything, the `sign` job refuses a branch whose replay changes the content, so it never reaches two trees that differ.
`.github/scripts/carry-verdicts.sh` is given two heads and cannot know what produced them, so it reads the trees and does not trust its caller.

The two cases above, the trees matching and the trees differing, were the whole rule. A third case occurred twice: the verdict is not in yet.
This job rewrote the branch before `Quality` concluded.
It read a check with no verdict and carried nothing forward, although every step of `Quality` passed.
This job now waits for the verdict of every gate before it rewrites anything, so it never carries a missing verdict.
`.github/scripts/check-run.sh` holds that rule, and a gate concluding is the event that starts this job.

The job can read a gate before GitHub reports its verdict.
The job once read no verdict for `Build` 13 seconds after `Build` concluded.
No later event started this job, and it reported `Sign-off` only when somebody ran it again by hand.
The pull request stays blocked until something starts this job again.
Closing the pull request and reopening it does that, with no write access.
[The sign job reads the last gate as having no verdict, and nothing starts it again](https://github.com/kalonji-tools/purba/issues/611) holds the measurement, in [issue-611.md L5-L18](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/last-gate-verdict-task/issue-611.md).

`.github/scripts/carry-verdicts.sh` holds the rule, and it is given the contexts it may carry and does not decide which ones qualify.
A gate that reads a commit message can never be carried, because the rewrite edits the thing that gate reads.
That is a property of such a gate and not a state to revisit.
It is the second reason `Origin` stays advisory, beside the one that already stood.
The `sign` job refuses on the origin rule before it rewrites anything, so the check would buy nothing as well.

A gate therefore keeps its verdict on the rewritten head, beside `Sign-off`, and a later run of this job reads it there.

The row on who wrote the origin trailer is the ceiling of the whole mechanism.
An agent can run `git commit -s` as easily as a person can, so the check reads a trailer and never the act behind it.

The row that tells a person from their agent was once strong and is now none.
The environment approval was the only act here an agent could not perform, and removing it removes that separation.
An agent that holds a person's credentials can approve as that person.
Whoever granted that access is answerable for what the agent does with it.

Any check that reads reviews must request every page.
The reviews endpoint returns 30 per page, and one pull request here reported zero approvals unpaginated when it carried one.

A check cannot bind the commit to the review by the reviewed commit id.
A rebase merge replays the commit under a new id, and the ids named by a review are absent from `main`.
The tree survives the replay.

A push that changes the tree dismisses the approval, and that was measured rather than reasoned.
So `dismiss_stale_reviews_on_push` reads the tree and not the commit.
The rule this job applies to a verdict is the rule GitHub applies to an approval.

The `sign` job in `.github/workflows/sign.yml` refuses a branch whose commits lack the origin trailer.
It then writes the acceptance trailer and reports the required status check `Sign-off`.
Read it back with `git log --format='%(trailers:key=Accepted-by)' <base>..HEAD`, which parses the trailer and does not match it as text.

[`main` requires only `Sign-off`, and accepts it only from `purba-sign`](a-required-check-of-main-counts-only-from-github-actions.md) says which reporter of `Sign-off` the ruleset accepts.

The rows above come from measurements in a throwaway repository. Three issues hold them: [Does the sign-off land in git, and in what order do liability, review and merge happen?](https://github.com/kalonji-tools/purba/issues/80), in [issuecomment-5713494711.md L3](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/sign-off-arms-prototype/issuecomment-5713494711.md) and [issuecomment-5713708511.md L5-L17](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/sign-off-arms-prototype/issuecomment-5713708511.md), [Write the sign job that records acceptance in the commit](https://github.com/kalonji-tools/purba/issues/103), in [issuecomment-5715650326.md L11-L17](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/sign-job-trailer-arm/issuecomment-5715650326.md), and [check that every commit carries the origin trailer its contributor owes](https://github.com/kalonji-tools/purba/issues/105), in [issuecomment-5720004252.md L18-L32](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/origin-trailer-prototype/issuecomment-5720004252.md).

The agent measured the exception above on this repository, because the setting is a property of the repository. [Two claims about bringing a branch current are false](https://github.com/kalonji-tools/purba/issues/166) holds the measurement, in [issuecomment-5820855129.md L3-L18](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/web-sign-off-defect/issuecomment-5820855129.md).

**The mechanism that writes `Accepted-by:` cannot run on a pull request from a fork.**
On the pull request event the token is read only, and the push is refused.
A maintainer allowed to modify the branch does not change it.
On the gate-completed event none of that holds, because the run starts from `main` and takes the permissions the workflow declares.

There the `sign` job skips a pull request from a fork, because its own `if:` compares the head's repository with this one.
A skipped job leaves no failed check run on the head of `main`.
On the pull request event, the `fork` job of `sign.yml` refuses a pull request from a fork.
The `sign` job never runs on that event.
[An outside contribution is applied, not merged](an-outside-contribution-is-applied-not-merged.md) carries such a contribution to a branch here first, where this mechanism writes the trailer as it does on any other branch.

The `sign` job also skips a pull request that closed before its gate finished.
The gate-completed event then names no pull request.
The branch of that pull request may also no longer exist.
On that event, the job writes a failed `Sign-off` on the head of the pull request when a rule refuses the branch or cannot run.
The job then exits 0, because its own check run lands on the head of `main`.
[On the gate-completed event, sign marks main red when the branch is gone or a commit is unsigned](https://github.com/kalonji-tools/purba/issues/888) holds the measurement, in [issuecomment-6753947762.md L5-L16](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/gone-branch-skip-probe/issuecomment-6753947762.md).

A pull request from a fork left three skipped `sign` runs on the head of `main`.
At that time, the first step of the `sign` job refused the pull request on its head.
[On the gate-completed event, sign refuses a pull request from a fork and marks main red](https://github.com/kalonji-tools/purba/issues/754) holds the measurement, in [issuecomment-6626569873.md L5-L11](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/fork-pull-request-probe/issuecomment-6626569873.md).

The row on whether the contributor read what they signed is the point of the whole mechanism, and no check can ever make it.
A detector good enough to suggest is not good enough to gate.

## Evidence

- **[sign-off-arms-prototype](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/sign-off-arms-prototype/).** The agent's prototypes on [Does the sign-off land in git, and in what order do liability, review and merge happen?](https://github.com/kalonji-tools/purba/issues/80), as they read on 2026-09-17. Arms A to D run in a throwaway repository, on which the agent account has only `pull` permission. Arm E measures a review approval on a mirror of purba's ruleset, across a push that keeps the tree.
- **[forgery-question](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/forgery-question/).** The agent's question [Can an act by a person be made impossible for their agent to forge?](https://github.com/kalonji-tools/purba/issues/106), as it read on 2026-09-17. It counts the signed commits on `main`. It also says that an amend by the sign job makes a new commit object. The copy is the version before the edit of 2026-09-23, which added the command that `CONTRIBUTING.md` gives a person.
- **[last-gate-verdict-task](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/last-gate-verdict-task/).** The agent's task [The sign job reads the last gate as having no verdict, and nothing starts it again](https://github.com/kalonji-tools/purba/issues/611), as it read on 2026-10-21. It times each run of the sign job on a pull request at head `04058df`. Only a re-run by hand posts `Sign-off`.
- **[origin-trailer-prototype](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/origin-trailer-prototype/).** The agent's prototype result on [Check that every commit carries the origin trailer its contributor owes](https://github.com/kalonji-tools/purba/issues/105), as it read on 2026-09-17. Four arms run a copy of purba's `sign.yml` on a repository whose ruleset mirrors `protect-main`. The ruleset has no bypass actor.
- **[sign-job-trailer-arm](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/sign-job-trailer-arm/).** The agent's prototype result on [Write the sign job that records acceptance in the commit](https://github.com/kalonji-tools/purba/issues/103), as it read on 2026-09-17. Arm L replays the branch of a pull request with three commits, and each commit takes the `Accepted-by:` trailer. One approval survives the rewrite of every SHA on the branch.
- **[web-sign-off-defect](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/web-sign-off-defect/).** The agent's measurement on the bug [Two claims about bringing a branch current are false](https://github.com/kalonji-tools/purba/issues/166), as it read on 2026-09-24. It gives two readings of the setting of the web sign-off on this repository, eight minutes apart.
- **[gone-branch-skip-probe](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/gone-branch-skip-probe/).** The agent's measurement on [On the gate-completed event, sign marks main red when the branch is gone or a commit is unsigned](https://github.com/kalonji-tools/purba/issues/888), as it read on 2026-11-09. A probe opens a draft pull request from `681e902`, closes it and deletes its branch. The three gates of that pull request then start three `sign` runs, and each one skips.
- **[fork-pull-request-probe](../evidence/liability-is-recorded-from-the-act-that-makes-it-true/fork-pull-request-probe/).** The agent's measurement on [On the gate-completed event, sign refuses a pull request from a fork and marks main red](https://github.com/kalonji-tools/purba/issues/754), as it read on 2026-11-04. It lists each run of a pull request from a fork, on `main` at `2159262`, and the head where each check run lands. No check run on the head of `main` failed.
