# purba borrows from Simplified Technical English rather than adopting it

## Context and Problem Statement

[An artifact holds the minimum that conveys its point](an-artifact-holds-the-minimum-that-conveys-its-point.md) put the defect in what an artifact admits.
It left how a sentence reads open.

The corpus was measured against the standard's rules before any rule was chosen.

| the records, measured | sentences |
|---|---:|
| read | 1,441 |
| over 25 words | 104 |
| with an `-ing` verb form | 63 |
| with a perfect or continuous tense | 28 |
| in the passive voice | 265 |

Two of these rules were already purba's.
`.template.md` says *"One idea in one sentence"* and *"Active voice"*, and names no source for either.

## Considered Options

- **The standard, adopted whole.** Fifty rules written for aircraft maintenance, to gain the few that bind prose here.
- **A tool that checks the standard.** The Vale package registry carries no entry for it, and every project that offers one calls itself an approximation.
- **A rule for every property that moved.** A reading level moves twelve grades when a writer appends a backticked name, so the number falls and the prose does not improve.

## Decision Outcome

**Reach:** `docs/decisions/*.md` `scripts/check-records.sh` `scripts/records.sh` `scripts/check-prose/**` `docs/agents/post-pass.md`

**Area:** writing

**purba borrows a prose rule from the standard, and never adopts the standard.**

purba quotes a borrowed rule in the words the standard uses, except the active voice, whose words [a record names the role, not the kind of entity, unless the kind is what it decides](a-record-names-the-role-not-the-kind-of-entity.md) sets.
No public source carries the rule numbers, so purba cites none.

**A rule refuses only where a command decides it.**

| the borrowed rule | force |
|---|---|
| no more than 25 words in descriptive text | refuses |
| no more than six sentences in a paragraph | refuses |
| the `-ing` form only as a technical noun | refuses |
| the simple tenses only | refuses |
| the active voice | reports |
| no wordy or formal word | reports |
| no part of a sentence left out | reports |
| one idea in one sentence | reports |
| no more than 20 words in a procedure | refuses |

[A part-of-speech tagger decides the tense rule](a-part-of-speech-tagger-decides-the-tense-rule.md) says which command refuses a tense.

**The active voice is reported and never refused.**
The rule admits the passive where a sentence cannot name who acts.
A command cannot decide whether a sentence can name who acts.
[A standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md).

**A list item carries a sentence and a paragraph, and a table cell carries neither.**
A cost under a Downside obeys the length rule and the limit of six sentences, so a bullet is no way past either.
A blank line splits a paragraph in a list item, as it does outside one.
A table holds numbers on purpose, and a length rule there would push them back into prose.

**A link counts as one word.**
Record prose carries no issue number, so a link is titled with the question its issue asks.
That title is owed rather than chosen, and charging its words to the sentence would refuse the sentence that obeys.

**A record writes a procedure as a numbered list, so the shorter limit reaches each item of one.**

**Downside:**

- **The approved dictionary is excluded.** The list is not obtainable here, so the largest rule in the standard binds nothing.
- **A numbered list that is not a procedure takes the shorter limit too.** A command cannot tell a procedure from a numbered list of names.
- **A procedure written as bullets keeps the longer limit.** Nothing checks that a procedure is written as a numbered list.
- **The rule numbers are absent.** A reader who holds the specification matches these rules to it by their words. The reader matches the active voice by its meaning.
- **An `-ing` form reaches the gate in two positions only.** The detector reads what follows a form of `be` or a word in its list of prepositions and conjunctions, so a gerund elsewhere passes.
- **A reported number binds nobody.** The passive voice is the largest deviation in the corpus and nothing refuses it.
- **Nothing reports a breach of one idea in one sentence already on `main`.** Only the post pass reports that rule. The pass judges only the lines a change adds.
- **Nothing reports a breach of one idea in one sentence in a change that a person writes.** [A change is specified before it is built](a-change-is-specified-before-it-is-built.md#decision-outcome) owes a post pass on work an agent wrote. No record owes a post pass on a person's work.

## Confirmation

| what proves it | where |
|---|---|
| `mise run lint:records` refuses a sentence over 25 words | `scripts/check-prose/check-prose.rs` |
| the same command refuses a sentence over 20 words in a numbered list | `scripts/check-prose/check-prose.rs` |
| the same command refuses a paragraph over six sentences, in a list item too | `scripts/check-prose/check-prose.rs` |
| the same command refuses an `-ing` form after `be` or a listed preposition or conjunction | `scripts/check-prose/check-prose.rs` |
| the same command refuses `has`, `have` or `had` with a participle | `scripts/check-prose/check-prose.rs` |
| the same command reports the passive voice and refuses nothing | `scripts/check-prose/check-prose.rs` |
| the same command applies each rule it refuses here to the comment of `.template.md` | `scripts/check-records.sh` |
| the post pass judges each added line against every rule this record reports | `docs/agents/post-pass.md` |
| the approved dictionary | a reader, and there will be no check |

Each refusal names the file and the line it found.
