# A commit message outlives its review

## Context and Problem Statement

Commit body length varies several-fold across comparable projects.

| corpus | mean body words, among commits that have a body | have a body |
|---|---|---|
| cargo | 36 | 42% |
| hypothesis | 49 | 67% |
| pytest | 64 | 92% |
| the frozen prototype | 65 | 88% |
| uv | 85 | 89% |
| git | 125 | 100% |
| ruff | 127 | 86% |

Length is no longer the defect.
A commit that adds a decision record repeats the record it adds.

| commits on `main` when this was decided | n | mean body words |
|---|---:|---:|
| add or change a decision record | 8 | 101 |
| do not | 5 | 200 |

Four of the five record commits then on `main` opened with the Context of the record in the same commit.
Two of those five went on to list the changes.
The commit is a second copy of a document that sits in the same tree.

There is no standard to appeal to.
No ISO, IEEE or RFC governs commit messages, Conventional Commits specifies only the machine contract, and git and the kernel specify the prose one.
Both of those assume the commit is the only durable artifact, because both are mailing-list projects with no issue tracker and no decision records.

The obvious fix was to let decision records absorb the rationale, and measurement killed it.
Across 47 repositories and 506,825 non-merge commits, projects that keep decision records write bodies of 42.2 words against 38.3 for those that do not. The result is null, and it points the wrong way.
Record corpora run at roughly one record per thousand commits, so they were never a reservoir large enough to absorb anything.

## Considered Options

- **Cap the body length in CI.** No commit-message tool caps body length, three ship body *minimums* instead, and a four-hundred-line body passes checkpatch with zero warnings. A number in CI is also the shape of check that cost the prototype thousands of lines of scripts for two recorded fires.
- **Divide by artifact: the record holds rationale, the issue holds deliberation, the commit holds the rest.** The measurement above killed it. No project documents such a division, and the substitution it assumes happens nowhere.

Permanence decides what is eligible. A second question decides what is written.

- **A named element list, with an exception for a record commit.** Every new kind of commit needs another clause, and the list already collides with itself. A body cannot both state the problem and not restate the diff, when the diff is the record.

## Decision Outcome

**Reach:** [commit message](../../CONTEXT.md#commit-message) `/prek.toml` `/.config/cliff.toml` `/AGENTS.md` `.github/scripts/ask-for-sign-off.sh` `.github/scripts/check-subjects.sh` `scripts/test/check-subjects.bats` `.github/workflows/commits.yml` `/CONTRIBUTING.md`

**Area:** workflow, writing

**A commit message carries what must outlive the review that produced it, and nothing else.**
Permanence is the only seam with precedent: four projects separate the commit message from review material on whether the text must outlive the review.

```mermaid
flowchart TD
  statement["a statement about the change"] --> make{"can the committer make it truthfully?"}
  make -- no --> acts["wherever the person who can make it acts: the review statement, the part no committer can make, stays where the reviewer acts"]
  make -- yes --> outlive{"must it outlive the review that produced it?"}
  outlive -- yes --> commit["the commit message: the origin statement, the part a contributor can make, belongs here"]
  outlive -- "no, the review consumes and discards it" --> pr["the pull request or the issue"]
```

[Liability is recorded from the act that makes it true](liability-is-recorded-from-the-act-that-makes-it-true.md) divides liability by who can make a statement.

**Subject.**

| rule | |
|---|---|
| form | conventional type, optional scope |
| mood | imperative, no trailing full stop, lower case after the colon |
| length | at most 72 characters |
| reference | the issue number, in parentheses, at the end |

The subject is the changelog entry.
git-cliff renders it directly, so it is read by users who never open the repository.

The issue number stays in the subject and does not move to a trailer.
`git blame` exposes the subject and no part of the body.
The reader who no longer remembers the details arrives through blame, and a trailer is invisible there.

The number is an instruction to the writer as well as an anchor for the reader.
Depth belongs on the issue, so the body stops at the conclusion and the number carries the reader the rest of the way.

**Body.**

**A body is owed when a true sentence about this change must outlive the review, and no other location already carries it.**
The subject is such a location.
Where no sentence survives, the subject stands alone.

- Addressed to the reader who no longer remembers the details, never to the reviewer.
- What any other location already holds is not written in the body again, and neither is what the diff already shows. [A register belongs to one location](a-register-belongs-to-one-location.md) names the locations and the register of each.
- It names what a change relates to, and never its position in a planned series. A series can shrink. A body cannot be corrected.

Subtraction keeps only what no other location carries.
It states the value of a commit rather than its length, and the two rules the named element list carries become instances of it.

**A rewrite carries more than a new record.**

[A decision record is rewritten, not amended](a-record-is-rewritten-not-amended.md) replaces a record in place, so the tree never says what that record used to say.

| the commit adds | the record holds | the body carries |
|---|---|---|
| a new record | the problem, the options, the cost | nothing, so the subject stands alone |
| a rewrite | the new state only | what was wrong before and why, unless the diff already shows it |

The commit body is the amendment history that record removes, and a diff that still shows the prior text removes nothing.

**Trailers.** `Assisted-by:` names the agent and model, plus any specialised analysis tool.

A contributor writes a `Signed-off-by:` trailer and no workflow writes one, for the reason given in [liability is recorded from the act that makes it true](liability-is-recorded-from-the-act-that-makes-it-true.md).

The `Assisted-by:` form names the agent and the model.
The kernel shipped that form, ran it for seven months, and replaced it with a bare `LLM`.
purba keeps the replaced form deliberately, because this project's premise is that provenance must be checkable. A bare `LLM` is not a fact anyone can check against anything.

A session URL trailer is not used.
It was applied zero times across 2,129 prototype commits, while `Assisted-by:` reached 84.7% under the same instruction. It is also a link no reader but its owner can follow.

**Downside:**

- **The central rule is unenforceable by design.** Whether a sentence must outlive its review is a judgement, not a string test, so nothing can gate it.
- **Subtraction fails silently.** A writer who judges wrongly writes nothing, the information is simply absent, and no reader learns that it was owed.
- **Naming the agent and model diverges from the only upstream convention** for AI attribution, and the gap widens if that convention settles.
- **The issue number is verified by nothing.** A wrong number still renders as a working link, and it spends about six characters of a seventy-two character budget.

## Confirmation

| rule | decidable | what holds it |
|---|---|---|
| conventional type and scope | yes | `subject-form` |
| lower case after the colon | yes | `subject-form` |
| the issue number in parentheses at the end | yes | `subject-form` |
| subject at most 72 characters | yes | `subject-length` |
| no full stop before the reference | yes | `subject-full-stop` |
| imperative mood | no, because English verbs are an open class | the code owner reads it |
| `Assisted-by:` present on agent work | no, because the message never says whether a machine helped | the code owner reads it |
| the reference names the issue the change answers | no, because every number in range resolves | the code owner reads it |
| a body is owed only where a sentence survives subtraction | no, because subtraction weighs what a reader already holds | the code owner reads it |
| the body carries only what outlives review | no, because permanence is a judgement | the code owner reads it |
| the body carries only what no other location carries | no, because it asks what every other location holds | the code owner reads it |
| a rewrite does not restate what its diff shows | no, because a diff is read and not parsed | the code owner reads it |
| the body carries no count of a planned series | weak: a pattern test suggests it and cannot confirm it | the code owner reads it |

`prek.toml` carries the hooks that hold five of these rows.
The code owner reads the rest.

The `Subject` job of `.github/workflows/commits.yml` runs the same hooks over each commit of a pull request.
It is not a required check, because [each pull request of Dependabot breaks the form until somebody reduces it](dependabot-proposes-each-newer-action.md#decision-outcome).
So a commit with a wrong subject can still merge when the reviewer ignores a red `Subject`.

A subject ends with an issue number in parentheses.
The standard is that the number names the issue the change answers.
A command can resolve a number and report whether that issue exists.
Existence is not the standard.
purba's issue numbers are contiguous, so a typo inside their range names a real issue.
A command that reads existence accepts such a typo.

| single-digit typos of the numbers on `main` at `37607d4` | |
|---|---:|
| substitutions possible | 1329 |
| of those, naming a real issue | 1026 |

[A standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md) rules on what follows.
A detector good enough to suggest is not good enough to gate.
Nothing here owes an issue, because purba decided against this check and did not defer it.

The planned-series row is weak in both directions.
A pattern test fires on the legitimate prose "the fourth Confirmation row", which counts a row and not a commit.
Three bodies on `main` name a position in a series of five that closed at three, and a body cannot be corrected.

The rule this record exists to state is that the body carries only what outlives review.
It is the one no check can ever enforce.
