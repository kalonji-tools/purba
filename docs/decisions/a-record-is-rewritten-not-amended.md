# A decision record is rewritten, not amended

## Context and Problem Statement

A decision record has to be trustworthy on one reading, and a reader does not replay the project's history.
The prototype's records were not.

| prototype corpus | |
|---|---|
| records | 19 |
| total lines | 3,373 |
| largest record | 1,226 lines, 36% of the corpus |
| amendment headings | 40, of which one record held 22 |
| records ever superseded | 0 |

The largest record broke its own container.
Amendments 6 to 20 sat underneath the Consequences heading, and nobody noticed.

| the title names | records | amendment headings | mean |
|---|---|---|---|
| a proposition | 10 | 6 | 0.6 |
| a topic | 9 | 34 | 3.8 |

Granularity is the primary cause. Mutability is the amplifier.

No-duplication discipline does not rescue this.
The prototype's context document pointed at records and did not restate them, and a pointer to an unreadable record does not make it readable.

## Considered Options

- **Append-only, with a status field and amendments.** The prototype had exactly this. Its supersede path was chosen zero times in nineteen records, and its status field became nine nested prose paragraphs.
- **A single-sentence record.** It is structurally capped, because a sentence cannot absorb twenty amendments. It lost on tooling: the most-starred record tool released nothing since 2018.

## Decision Outcome

**Reach:** `docs/decisions/*.md` `scripts/check-records.sh` `scripts/check-prose/check-prose.rs` `scripts/list-records.sh` `scripts/records.sh` `scripts/test/list-records.bats` `scripts/test/records.bats` `/AGENTS.md` `.github/workflows/records.yml` `.github/scripts/post-record-thread.sh` `docs/agents/post-pass.md`

**Area:** writing

**A record is a Markdown file at `docs/decisions/<proposition-slug>.md`, it reads as current state, and it is replaced rather than annotated.**
A public Markdown convention, cut to its minimum, has no runtime, so nothing can go dead, and its Confirmation section already is the staleness mechanism.
`mise run lint:records` is its fitness function.

A decision record is the exception to [an artifact is rewritten until its direction is agreed](an-artifact-is-rewritten-until-its-direction-is-agreed.md).
Every other artifact this project writes freezes once its direction is agreed.
A record does not.

Four sections are required, in order:

1. Context and Problem Statement
2. Considered Options
3. Decision Outcome
4. Confirmation

Consequences is optional. The downside is required, inside Decision Outcome.
A record that links a copy of its evidence ends with Evidence, after Confirmation.
[A record keeps a copy of the evidence it cites](a-record-keeps-a-copy-of-the-evidence-it-cites.md#decision-outcome) says what the section holds.

The title is a proposition.
Filenames carry no numbers.
A record keeps the file name it was born with, so each link to it holds.
`ls`, `grep`, `mise run list:records` and the index of [a record names its area, and docs/README.md lists the records by area](a-record-names-its-area-and-docs-readme-lists-the-records-by-area.md) are the whole interface.

Records cite each other by proposition, never by number.
A proposition survives a rename and is falsifiable at a glance.
A number cannot be checked against the thing it names, and one prototype record was cited inverted twice.

When one record excepts another, the general record names the exception and links it, and the exception links back.
A general rule that hides its exception is a trap, because the reader who applies the rule never opens the record that would correct them.
The link is prose inside the section it bears on, and never a status field.

Issue numbers never appear in record prose.
The record states what is true, the issue states what happened, and the prototype leaked 417 issue references the wrong way across that line.

A link titled by the question its issue asks is one exception, and it is a citation of the question rather than of the number.
A title is falsifiable where it stands and a bare number is not. A reader who never opens the link still knows what was claimed.

A name that holds an issue number as part of an address is the other exception.
[A record keeps a copy of the evidence it cites](a-record-keeps-a-copy-of-the-evidence-it-cites.md#decision-outcome) names the copy of an issue body or a pull request body for the address of its source, as `issue-<n>.md` or `pull-<n>.md`.
A link to the copy names the file.
A path at a commit is an address too, as `prototypes/1015-form/` at `7d7d4d03`, and so is a branch, as the `proto/<issue>-<slug>` of [the branch of a research, a prototype or a task goes when its map closes](a-prototypes-branch-goes-when-its-map-closes.md#decision-outcome).

The number is part of an address, as it is in the address of a link. The caption of the item that holds the copy of an issue body or a pull request body links the issue by its title.

A programme is a set of issues, not a record.

**Downside:**

- **The structural cap is gone.** Four sections absorb twenty amendments where one sentence could not, so the 1,226-line record can happen again. What replaces the cap is weaker: a minimal template, a set of issues, a command that cannot see content, and [a new question gets a new record](a-new-question-gets-a-new-record.md).
- **A file name can drift from its title.** `ls` then shows a proposition the record no longer states. The index shows the title.
- **Making Consequences optional costs a real check.** Two prototype amendments found genuine drift in an audit of a large Consequences section.
- **A record must be rewritten whenever an issue it waits on closes.** The [post pass](../../CONTEXT.md#post-pass) prompts that rewrite only on work an agent wrote, when a commit subject names the issue. The Confirmation states the obligation and says no check decides it. An issue can close for reasons that have nothing to do with the record that named it.

## Confirmation

`mise run lint:records`, over `docs/decisions/`, checking only what is decidable:

| check | strength |
|---|---|
| the four sections are present, in order, and an optional section stands only where it may | strong |
| record prose carries no bare issue number | strong |
| a record carries no numbered-record citation | strong |
| a sentence stays on one line | strong |
| a Confirmation that says a gate is unwired names the issue that will wire it | strong for the link, weak for the admission, which is matched as a phrase |
| a Decision Outcome opens with a [reach](../../CONTEXT.md#reach) | strong |
| a pattern in a reach matches a tracked file | listed, never refused |

[A record names every location where it applies](a-record-names-every-location-where-it-applies.md) holds the rules of a reach.

`mise run lint` runs the command.
`Quality` runs it whenever a pull request changes a path that the command reads.
`Quality` stops a merge through `Sign-off`.
So the command refuses a broken record at a merge, and nothing runs it at a commit.
Whether a sentence admits an unwired gate is a judgement, so the check that finds one may suggest and may not gate.
The command lists each record whose Confirmation holds a phrase that admits one and names no issue, and refuses none of them.

The code owner reads whether an issue that a record says owes work is still open, and no check decides it.
A record cites two kinds of issue.
The first is one it waits on, and it must be open.
The second records where a measurement was made, or its question decided a part of the record.
It is closed by the time the record cites it.
One record here cites both, so a state check alone refuses it wrongly.

A merged record links an issue that closed while the gate it owned stayed unwired, and nothing read the two together.
The check for an unwired gate reads the link and never the claim, because the link is the part a command can decide.

Two things are never gateable: whether a record states one decision, and whether it is still true.
The code owner judges both, and is the only reader who can.
