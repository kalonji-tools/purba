# A change is specified before it is built

## Context and Problem Statement

purba follows a sequence of steps, and no file states it.
The sequence was decided on an issue that closed with no pull request, so its answer lives in one comment.

The answer itself drifted.
Later decisions removed some of its gates and changed another, and the comment still reads as current.

| fact | source |
|---|---|
| GitHub opens no pull request on a branch with no commit beyond its base | [issuecomment-7126279475.md L32-L36](../evidence/a-change-is-specified-before-it-is-built/empty-branch-probe/issuecomment-7126279475.md) |
| Replay refuses a commit that replays empty | [`check-replayable.sh` L112-L115](https://github.com/kalonji-tools/purba/blob/f35bd5eb/scripts/check-replayable.sh#L112-L115) |
| a change with no new behaviour names the test that covers its code, and pushes no test first | [an implementation follows test-driven development, L54-L55](https://github.com/kalonji-tools/purba/blob/f35bd5eb/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L54-L55) |

## Considered Options

- **The plan before every change that a runner executes.** A change with no new behaviour whose code a test covers cannot write its plan first.
  GitHub opens no pull request without a commit, and Replay refuses an empty commit.
  Such a change has no test to push first, so its first commit is the implementation.

## Decision Outcome

**Reach:** [issue](../../CONTEXT.md#issue) [design spec](../../CONTEXT.md#design-spec) [pull request](../../CONTEXT.md#pull-request) [implementation plan](../../CONTEXT.md#implementation-plan) [post pass](../../CONTEXT.md#post-pass) [debrief](../../CONTEXT.md#debrief) `/AGENTS.md` `/CONTRIBUTING.md` `/.config/tasks.toml` `.github/PULL_REQUEST_TEMPLATE.md` `docs/agents/post-pass.md`

**Area:** workflow

**A change is specified before it is built, and it moves through four phases that each leave one artifact for one reader.**

```mermaid
flowchart LR
  D["<b>Design</b><br>file the issue<br>triage<br>design spec"]
  I["<b>Implement</b><br>implementation plan<br>implement<br>post pass"]
  R["<b>Review</b><br>review<br>reduce the commits, where wanted<br>sign"]
  M["<b>Merge</b><br>required gates green<br>merge<br>debrief, where it differs"]
  D -- "the issue type is set" --> I
  I -- "marked ready" --> R
  R -- "rework, as a new commit" --> I
  R -- "approved" --> M
```

| phase | leaves | for |
|---|---|---|
| Design | a [design spec](../../CONTEXT.md#design-spec) | the [coder](../../CONTEXT.md#coder) |
| Implement | a [pull request](../../CONTEXT.md#pull-request) | the [reviewer](../../CONTEXT.md#reviewer) |
| Review | an approval | purba, which derives the [acceptance](../../CONTEXT.md#acceptance) from it |
| Merge | commits on `main` | every later reader |

**No spec, no implementation.**
An issue is specified when its type is set.
[An artifact is rewritten until its direction is agreed](an-artifact-is-rewritten-until-its-direction-is-agreed.md) makes the type the declaration, and this record relies on it.
The type is set once the person who decides agrees to the spec, and never before.
An agent may then set it for that person.
[purba records delegation and does not prevent it](purba-records-delegation-and-does-not-prevent-it.md).

**Two changes owe no design spec.**

- A pull request that a machine opens.
- A [repair](../../CONTEXT.md#repair).

Both still name an issue.
Whether a change is a repair is a judgement, and the reviewer makes it.

**A question is not exempt.**
The answer to a question is posted on its issue as the design spec, and the record is its implementation.

**Anybody may take an open issue that nobody works on, unless its text says otherwise.**
A comment on the issue says who takes it.
A maintainer then assigns the issue to them.
Unless the change is a repair, whoever takes an issue with no type proposes its spec in a comment.
That comment tags a maintainer.
A maintainer answers it within 3 days.

**A rule somebody acts on lands in a tracked file before its issue closes.**
Research, a refusal and a decision to build no gate may close on the tracker.

**An issue is filed at any point.**
A defect found in the implementation is filed then, and never waits for a design.
[Triage](../../CONTEXT.md#triage) follows the filing.

**The time a spec is written is not fixed.**
A milestone design may specify every issue it holds.
The spec is read against the tree when the issue is taken up, and narrowed where the tree moved.

**An [implementation plan](../../CONTEXT.md#implementation-plan) is owed before the implementation.**
It shows the reviewer how the author meant to build the change.
It stays in the pull request for whoever later fixes or maintains the code.
Nobody has to approve it.

Where no runner executes the change, the author writes the plan when the pull request opens as a draft.
The same holds for a change with no new behaviour whose code a test already covers.
The plan says that it follows the implementation.
It need not name the commits.

[A register belongs to one location](a-register-belongs-to-one-location.md) names the register that says where the plan is written.

**The [post pass](../../CONTEXT.md#post-pass) is owed on work an agent wrote.**
[Run a post pass](../agents/post-pass.md) says how to run one.
The agent owes a new pass after each review round that changes the patch, or that changes the records that `mise run list:records` names.
It owes the pass only when it wrote a commit of the round, and it posts the pass before it asks for the next review.
A round that only signs the branch, reduces the commits, or rebases with no conflict leaves the patch as it was.

**A pull request opens as a draft.**
Marked ready, it asks for the reviewer.
[The agent that marks a pull request ready watches it](the-agent-that-marks-a-pull-request-ready-watches-it.md).

**An open pull request keeps its history.**
A change made in review is a new commit, so the reviewer sees what moved since the last round.
The branch is rewritten only to follow `main`.
Once the reviewer is satisfied, the commits may be reduced to the ones [a commit message outlives its review](a-commit-outlives-its-review.md) asks for.
The person then signs the branch, and [`CONTRIBUTING.md`](../../CONTRIBUTING.md) says how.
No sign-off is owed before that.

[One pull request answers one issue](one-pull-request-answers-one-issue.md).

**A [debrief](../../CONTEXT.md#debrief) is owed when the merged change differs from its implementation plan.**

**A [gate](../../CONTEXT.md#gate) runs at any point before the review.**
`.config/tasks.toml` names the ones a contributor runs, and `CONTRIBUTING.md` names what refuses a merge.

**Downside:**

- **Nothing refuses any of it.** Every step is a convention, and only the reviewer notices one that was skipped.
- **The repair exemption is a judgement.** A change that carries a decision can be called a repair, and it then merges with no spec.
- **An agent can set the type with no agreement behind it.** Nothing tells the two acts apart afterwards.
- **A spec written early goes stale.** The read against the tree is all that catches it, and nothing prompts that read.
- **`Origin` reads red through the whole review.** The branch stays unsigned until the reviewer is satisfied, so that check says nothing before then.
- **Each new pass costs about 140k tokens.** [Does a sweep of each prose rule find the prose breaches the agent missed?](https://github.com/kalonji-tools/purba/issues/391) measured it, in [issuecomment-6078214981.md L41-L46](../evidence/a-change-is-specified-before-it-is-built/prose-sweep-cost/issuecomment-6078214981.md). The reviewer also reads one more comment on the pull request for each pass.
- **The record is rewritten when a step changes.** [A location inherits its readers](a-location-inherits-its-readers.md) refused to key itself to stages for that reason.
- **The plan of a change no runner executes, or of a change with no new behaviour whose code a test covers, follows its implementation.** The reviewer cannot tell whether the author fitted the plan to the diff.

## Confirmation

No command decides any of this, and none is planned.
Each step leaves something a reader can look for.

| step | what shows it |
|---|---|
| the issue is specified | `gh issue view <n> --json issueType` |
| the issue is taken | a comment on the issue, and its assignee |
| the spec came first | the body of the issue or a comment on it, earlier than the pull request |
| the pull request asks for review | it is not a draft |
| the history was kept | each force push between two review rounds leaves the patch as it was, unless it resolves a conflict with `main` |

[`AGENTS.md`](../../AGENTS.md) carries these steps to an agent before it acts.

## Evidence

- **[empty-branch-probe](../evidence/a-change-is-specified-before-it-is-built/empty-branch-probe/).** The agent's probe on the pull request [docs(decisions): a covered change writes its plan with its draft](https://github.com/kalonji-tools/purba/pull/1224), as it read on 2026-11-24. It ran against a throwaway repository of the agent's account, never against purba.
- **[prose-sweep-cost](../evidence/a-change-is-specified-before-it-is-built/prose-sweep-cost/).** The agent's resolution of [Does a sweep of each prose rule find the prose breaches the agent missed?](https://github.com/kalonji-tools/purba/issues/391), as it read on 2026-10-09. A second agent read the added lines of a change with the prose rules, in repeated runs.
