# Run a post pass

[A change is specified before it is built](../decisions/a-change-is-specified-before-it-is-built.md#decision-outcome) says when an agent owes a [post pass](../../CONTEXT.md#post-pass).

## The steps

1. Read the branch for what can be removed or improved.
2. Run `mise run list:records`. It prints the records on every pull request, the records this change names, and the record lines that may hold a stale sentence.
3. Judge the change against the records. Read the diff, the commit messages, and the Decision Outcome of each record on the first two lists. Read in full each record that the change edits. Judge each line on the third list. [A decision record is rewritten, not amended](../decisions/a-record-is-rewritten-not-amended.md#confirmation) says which cited issue makes a line stale.
4. Judge the prose. Run `mise run list:records -- --added 'docs/decisions/*.md'`, and judge each line it prints against every rule that [the prose record](../decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md#decision-outcome) reports.
5. Judge the claims. Read the pull request body and the design spec, and judge each [claim](../../CONTEXT.md#claim) in them against [a claim links what decides it](../decisions/a-claim-links-what-decides-it.md#decision-outcome).

Run steps 3, 4 and 5 each in a context that did not write the change.
Run the three in parallel where you can.

## The comment

Post the pass as one comment on the pull request.
Its heading names the number of the pass, the head that the pass read, and its breaches in words, as in `Post pass 2 of 79a5482e: 2 breaches, both fixed`.
Each part of the pass follows as one `<details>` element, in this order:

| part | `<part>` | what it holds |
|---|---|---|
| Since pass `<n-1>` | `since` | each line of the pass that this one replaces that is no longer true, and why |
| Breaches | `breaches` | each breach that this pass found, with the commit or the edit that fixed it, if one did |
| Records (step 3) | `records` | each check that held only through a judgement |
| Prose (step 4) | `prose` | each check that held only through a judgement |
| Claims (step 5) | `claims` | each check that held only through a judgement |
| Remove or improve | `improve` | what can be removed or improved |
| Lists of records | `lists` | a link to each record that this change names |
| Coverage | `coverage` | what the pass read, what it did not measure, and what it did not judge |

The `<summary>` of each part gives the name of the part and its result in words, with no mark.
So the comment with each part closed is the index of the pass.
The part "Breaches" is open, and each other part is closed.
Each `<summary>` starts with `<a id="pass-<n>-<part>"></a>`, so that a link to `#user-content-pass-<n>-<part>` opens the part.

A breach is only in the part "Breaches", and the summary of its step counts it.
A part of a step does not carry a check that a link or a probe decides.
It carries each check that held only through a judgement, and says that the check is a judgement.
A step with no breach and no judgement says "no breach" in its summary.
A stale sentence is a breach of [a decision record is rewritten, not amended](../decisions/a-record-is-rewritten-not-amended.md#decision-outcome).

The summary of the part "Lists of records" gives the count of each of the three lists.
The part does not repeat the first or the third list, because `mise run list:records` prints them again from the head.
When the change names no record, the count is 0 and the part links nothing.

Post the comment even when the pass finds no breach.
Also write each breach that you do not fix in the pull request body, under "What you must decide".

A new pass reads the whole change, and posts the whole pass again.
It supersedes the pass it replaces by the procedure in [an artifact is rewritten until its direction is agreed](../decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md#decision-outcome).
Its first part, "Since pass `<n-1>`", carries what that procedure asks the replacement to carry.
When no line of the earlier pass is false, that summary says "nothing died".
The first pass has no such part.

## What belongs in this file

This section is the register of this file, and [a register belongs to one location](../decisions/a-register-belongs-to-one-location.md#confirmation) names it.

A line belongs here when it says how to run a post pass, or what its comment carries.
This file links a rule that a record holds, and never states it.
