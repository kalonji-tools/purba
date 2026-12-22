## Question

**A personal goal is enforced by a project mechanism. Is it a project goal, or does it leave the mechanism?**

⚠️ **This body was rewritten on 2026-09-29.** The first version asked how to word the rule. The second rested on a false premise, corrected in the comments below. The question itself has not changed.

In the human's words, on the review that re-scoped it:

> this is not a project goal this is a personal goal that is why it is not recorded. now that I recollect it correctly the reason this came about is the want to understand and comprehend the project as it grows exponentially.

## The claim exists in three versions, and they disagree

Measured on `main` at `e84035d`. The strictest version is the one a reviewer sees.

| location | text |
|---|---|
| `.github/scripts/post-record-thread.sh`, posted by `records.yml` | **The Decision Outcome is written by a person, or the change does not merge.** An agent writing it satisfies the letter and voids the rule. |
| `docs/decisions/significance-is-declared-not-detected.md` | The human owns the Decision Outcome. An agent may draft it where the human has shown, in review, that the points are read and understood. |
| the practice, set by the human on #63 | the agent writes it, the human reviews and pushes back, and both rewrite it |

The posted sentence is the oldest. #53 introduced it on 2026-09-11. #114 rewrote the record on 2026-09-19 and did not carry it across.

## What the gate has done since #114

28 pull requests touching `docs/decisions/` have merged since that rewrite.

| how the thread was discharged | count |
|---|---:|
| the human wrote the Decision Outcome | **0** |
| the human authorised a draft with words in the thread | **0** |
| the thread resolved, with no words at all | **28** |

Commits authored by the human account on those 28 branches: **0**. Every approval body is the single token `LGTM`.

⚠️ **The claim has never changed a merge.** Substantive review words do exist elsewhere on some pull requests, so the review loop is real. Nothing it produces reaches the thread that claims to gate it.

## The thread binds, and the workflow says it must not

`records.yml` states its own intent in the file header:

> Never gate this. The thread has to be readable while the reviewer decides, not after they approve.

The ruleset makes that false. `protect-main` sets `required_review_thread_resolution: true`, with `bypass_actors: []` and `current_user_can_bypass: never`. A review thread is therefore a required click.

⚠️ **Whether that parameter held before 2026-09-26 cannot be measured.** GitHub exposes no ruleset history, and that date falls after 21 of the 28 merges. The 28 resolutions are measured either way.

## Decide

1. Does comprehension become a project goal? If it does not, the claim leaves the posted thread.
2. The record carries the claim too, across six lines. Which of them are project rules?
3. Does the post keep blocking a merge, or does it only inform?
4. With no click required, nothing records that the two never-gateable questions were judged. Is that gap stated and accepted?
5. Where does the reason land, so that a later reader does not restore the gate?

## Out of scope

- The order of sign-off, liability and review. That is #80.
- Rewriting the records for alignment and truth. That is #89.
- Any pull request currently open. The rule as written stands until this ticket changes it.
