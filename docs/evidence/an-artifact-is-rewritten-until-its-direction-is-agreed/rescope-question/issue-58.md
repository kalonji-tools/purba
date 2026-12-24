## The question

**When an issue or a pull request is re-scoped, what marks the superseded part as no longer true?**

Today nothing does. A re-scope is appended as a comment, the body it contradicts is left standing and unmarked, and the reader is expected to reconcile the two. **The reader reconciles them wrongly.**

## Measured on this project, 2026-09-11

[#53](https://github.com/kalonji-tools/purba/issues/53) was re-scoped on 2026-09-10 by [comment `5620876089`](https://github.com/kalonji-tools/purba/issues/53#issuecomment-5620876089). The body above it was not touched.

| where | what it says |
|---|---|
| the title | *"Gate the `Signed-off-by` rule with a **check** that can fail a merge"* |
| the body, **Done when** | *"a pull request containing a commit without a valid sign-off **cannot merge**"* |
| the body, **Decide** items 1 to 5 | five questions about building that check |
| the re-scope comment | ⚠️ *"Gating that trailer, as this ticket originally proposed, would make the premature claim mandatory rather than making the certification real."* |

**The cost, on the next working day:** an agent opened #53, read the body first, and built a round of design questions on the premise the re-scope had already killed. The human corrected it by hand with *"did we not agree that we have a chicken or the egg problem"*. **The re-scope comment was present, correct, and had been read. It still lost to the body, because the body reads as current and carries no mark saying it is not.**

⚠️ **A convention that a reader must hold in their head is the failure, not the reader.** Both parties here had the whole record.

## This project has already decided the same question, for a different container

`docs/decisions/a-record-is-rewritten-not-amended.md` answers it for decision records:

> A record is a Markdown file at `docs/decisions/<proposition-slug>.md`, it reads as current state, and it is **replaced rather than annotated**.

It rejected annotation on measured grounds, from the prototype corpus:

| prototype corpus | |
|---|---|
| amendment headings | 40, of which one record held 22 |
| records ever superseded | 0 |

> The largest record broke its own container.
> Amendments 6 to 20 sat underneath the Consequences heading, and **nobody noticed**.

⚠️ **The issue tracker runs the rejected design.** An issue body plus an append-only comment stream *is* amend-in-place-and-hope. The corpus that killed it was 19 records; purba's tracker is at 57 issues and rising.

## What has to be decided

1. **Which mechanism?** Named candidates, none chosen:
   - **Strike the superseded spans** in place with `~~ ~~`, leaving them readable and visibly dead.
   - **A banner at the top of the body**, body otherwise untouched: `⚠️ SUPERSEDED IN PART BY <link>`.
   - **Rewrite the body**, and preserve the old one in a comment. ⚠️ This is the decision-record answer applied to the tracker, and it is the only candidate that makes the body read as current state.
   - **A `superseded` label.** Cheapest. ⚠️ It marks the *issue*, never the *span*, and #53's defect is span-level: three sections died and the rest stands.
2. **Does it apply to pull requests?** ⚠️ The existing rule is *never edit a pull request description after merge, because the description is the historical record of intent.* **A strike preserves the record and a rewrite destroys it**, so these two candidates do not fare alike here. Decide whether merged pull requests are exempt, and say why.
3. **Who does it, and when?** The re-scope author, in the same action that writes the re-scope. ⚠️ **An agent routine is not a mechanism** — [#50](https://github.com/kalonji-tools/purba/issues/50) measured an identical instruction block at **83.9 %** and **0 %**.
4. ⚠️ **Is any of it gateable?** Against [#21](https://github.com/kalonji-tools/purba/issues/21)'s admission test, question 4 is the hard one. *"Has this issue been re-scoped?"* is **not decidable**. A weaker decidable proxy may exist — for example, *a body carries a `Status:` line that parses* — and a weaker proxy that gates beats a strong rule that does not. **Or this lands in the third home [#53](https://github.com/kalonji-tools/purba/issues/53) identified: a required review thread.** Decide which home, explicitly.
5. **Does the title count?** #53's title still names the check it no longer builds. A title cannot carry a strike-through in GitHub's list view. ⚠️ **The title is the only part of an issue most readers ever see.**

## Not in scope

- Re-scoping #53 itself. That is done, and this ticket exists because doing it was not enough.
- The decision-record rule. It is settled and this does not reopen it.

## Possible edge, deliberately not wired

⚠️ **[#46](https://github.com/kalonji-tools/purba/issues/46) writes `CLAUDE.md`.** If this convention turns out to be prose, #46 is blocked on this ticket. The edge is **not** set, because the answer may be a gate or a required thread instead, and a wrong dependency edge is worse than an absent one. Wire it once question 4 is answered.
