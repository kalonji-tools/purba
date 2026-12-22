# The person owns the Decision Outcome

## Context and Problem Statement

A record's Decision Outcome states what purba decided.
[Architectural significance is declared, not detected](significance-is-declared-not-detected.md) sends every change to a record through the code owner's review.
It does not decide who answers for the decision that review accepts.

When purba took this decision, the places that stated the rule disagreed.

| where | what it said |
|---|---|
| a thread posted on each pull request that changed a record | the Decision Outcome is written by a person, or the change does not merge |
| `significance-is-declared-not-detected` | an agent may draft it where the person has shown, in review, that the points are read and understood |
| the practice | the agent writes it, the person reviews and pushes back, and both rewrite it |

## Considered Options

- **The person writes it, or the change does not merge.** A gate over a judgement measures only that someone clicked. [A standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md).
- **An agent drafts it only where the person showed, in review, that the points are read and understood.** Comprehension is the person's own goal, and not the project's.

## Decision Outcome

**Reach:** `.github/CODEOWNERS` `docs/decisions/*.md` `/AGENTS.md`

**Area:** writing, workflow

**The person owns the Decision Outcome.**
`.github/CODEOWNERS` routes the directory and the required approval pins it, so the rule is decidable and true.
Work an agent wrote is welcome, and nothing about it changes what the reviewer reads for.

**Downside:**

- **Nothing shows that the person read the Decision Outcome they own.** The approving review is the only trace, and it does not say what was read.

## Confirmation

`.github/CODEOWNERS` assigns `/docs/decisions/` to the person.
The ruleset requires that owner's review on a pull request that touches it.
Read it back from the ruleset with `require_code_owner_review`.

[Is the Decision Outcome rule a project goal, and if not, what is it doing in the merge path?](https://github.com/kalonji-tools/purba/issues/96) measures the versions above, in [issue-96.md L13-L19](../evidence/the-person-owns-the-decision-outcome/decision-outcome-question/issue-96.md).

## Evidence

- **[decision-outcome-question](../evidence/the-person-owns-the-decision-outcome/decision-outcome-question/).** The agent's question of [Is the Decision Outcome rule a project goal, and if not, what is it doing in the merge path?](https://github.com/kalonji-tools/purba/issues/96), as it read on 2026-09-29. It quotes three versions of the rule that disagree, on `main` at `e84035d`. It shows that on each of 28 merged pull requests, the thread that `records.yml` posts resolved with no words.
