# A register belongs to one location

## Context and Problem Statement

purba writes into thirteen locations.
Three of them state how to write there.

| location | states how to write there |
|---|---|
| commit message | yes, in [a commit message outlives its review](a-commit-outlives-its-review.md) |
| `docs/decisions/` | yes, in `docs/decisions/.template.md` |
| `CONTEXT.md` | yes, in [a term belongs to the glossary](a-term-belongs-to-the-glossary.md) |
| the other ten | no |

[A location inherits its readers](a-location-inherits-its-readers.md) says who reads each location.
It does not say what belongs there, and a reader who arrives at an undescribed location writes whatever the last author wrote.

The prototype shows the cost of a rule that nothing carries.
It shipped two issue forms with required fields and one pull request template.

| prototype corpus | n | carry the template structure |
|---|---:|---:|
| issues | 1,317 | 0 |
| issues carrying the form's title prefix | 1,317 | 0 |
| pull requests carrying two of the template's three headings | 899 | 0 |
| the one pull request from an outside contributor | 1 | 0 |

The cause is mechanical rather than a failure of discipline.
A template is rendered by the client that opens it, and 1,317 of 1,317 issues plus 849 of 899 pull requests arrived through the API.
GitHub's own documentation says the setting that hides the blank-issue link "encourages" template use.

purba's two busiest locations already disagree with each other.

| | issues | pull requests |
|---|---:|---:|
| written so far | 74 | 11 |
| distinct second-level headings | | 33 |
| opening with `## Question` or `## Task` | 72 | |
| carrying no second-level heading at all | 0 | 3 |

The issue reached 72 of 74 with nothing enforcing it.
The pull request has no shape to preserve.

## Considered Options

- **One register, written as the same dimensions for every location.** A commit subject, a record and an issue distribute information for different reasons. One vocabulary forced over them makes a table that reads well and decides nothing.
- **A register per location, written inside this record.** [A record is rewritten, not amended](a-record-is-rewritten-not-amended.md) governs records. It points at its template and does not restate it. A rule kept three clicks from the author is a rule they do not read.
- **A template, relied on as the mechanism.** The measurements above refute it. A template reaches the web interface and reaches nothing else.
- **A required status check over the pull request body.** It is the one location purba could gate this way. The gate would buy a shape that costs nothing to state, and refuse work over a heading. The project would rather lose the guarantee than spend a reviewer's merge on prose.
- **A workflow on every issue, checking its headings.** An issue has no merge event, so the check can only label after the fact. It would fire on every issue of one author who already follows the rule.

## Decision Outcome

**Reach:** [commit message](../../CONTEXT.md#commit-message) [pull request](../../CONTEXT.md#pull-request) [issue](../../CONTEXT.md#issue) [published comment](../../CONTEXT.md#published-comment) [unpublished comment](../../CONTEXT.md#unpublished-comment) [refusal](../../CONTEXT.md#refusal) `docs/decisions/.template.md` `.github/PULL_REQUEST_TEMPLATE.md` `.github/ISSUE_TEMPLATE/**` `/AGENTS.md` `/CONTEXT.md` `/LANDSCAPE.md` `/.config/cliff.toml` `scripts/report.sh` `scripts/records.sh` `scripts/check-records.sh` `.github/workflows/*.yml` `docs/agents/post-pass.md` `docs/agents/test-critique.md` `docs/agents/claim-walk.md`

**Area:** writing

**A register belongs to one location, and this record names it and does not hold it.**

**Two layers.**

Distribution belongs to purba.
It says what information belongs at a location.

Voice belongs to the language, and only where that language runs a tool that enforces it.
Elsewhere voice is convention.
An unpublished comment carries such a register: best practice, and a gate holds only its links and the paths it cites.
What belongs in one at all is held by [An unpublished comment carries what no other location carries](an-unpublished-comment-carries-what-no-other-location-carries.md).

**The published comment is split across both layers.**

The language's convention governs how it reads, and purba governs which artifact earns one.
A published comment covers every artifact purba exposes.
It also covers a private artifact that carries heavy traffic.
The reader who arrives at one is in the same position as a reader who arrives at a public one.
It is curated rather than accumulated, so an artifact that earns none carries none.

**Named, not held.**

The register is a file in the tree, or a convention named from outside.
The location's own author writes it.

**A register never defines a word.**
It states how information is distributed within one location.
What a term means belongs to the glossary, and [a term belongs to the glossary](a-term-belongs-to-the-glossary.md) holds it.

**A derived location inherits its source's register.**

The CHANGELOG renders commit subjects, so a bad changelog line is a commit subject defect.
Python's `__doc__` and the type stub render the Rust doc comment.

**A register is written when the location needs one.**

A location does not open without a reader and a register.
Both prototype wikis opened with neither, and wrote 0 pages in 4 months.

**A gate holds the decision record's register.**

`mise run lint:records` refuses a record that breaks a rule a command can decide.
It also reads the register, the comment of `docs/decisions/.template.md`, by each prose rule it refuses in a record.
It refuses a bare record name in that comment that no file holds.
`Quality` runs it whenever a pull request changes a path that the lint reads.
Considered Options says why no gate holds the pull request's register or the issue's.

A gate also holds other registers, in whole or in part.
The `gated` column of Confirmation names each one.

The pull request's register is `.github/PULL_REQUEST_TEMPLATE.md`.
It carries a section addressed to the reviewer that names what they must decide.
It carries the implementation plan.

A pull request holds the discussion of how the subject was implemented, between the author, the co-author and the approver.
That discussion is consumed by the review and does not travel, which is why [a commit message outlives its review](a-commit-outlives-its-review.md) keeps it out of the commit.
These are titles for the parties to one pull request, and the roster in [an actor is what it does, not what it is](an-actor-is-what-it-does-not-what-it-is.md) names readers rather than parties.

**Downside:**

- **Every register depends on an author who reads it.** Nearly every issue here was written by one, so the evidence says nothing about a second author or an outside contributor.
- **A register can drift from the record that names it.** Naming is a pointer and nothing compares the two.
- **The closed locations hold no register.** This record is revisited every time one opens.

## Confirmation

| location | its register | decidable | gated |
|---|---|---|---|
| commit message | [a commit message outlives its review](a-commit-outlives-its-review.md) | partly, and that record lists which rows | no, `commit-msg` hooks refuse at the commit, and the `Subject` job names each subject that breaks the form |
| `docs/decisions/` | `docs/decisions/.template.md` | yes, the sections in order, and the refused prose rules in the register itself | yes, `mise run lint:records` |
| `CONTEXT.md` | [a term belongs to the glossary](a-term-belongs-to-the-glossary.md) | yes, a heading, one or two sentences, and no link that leaves the file | no, and its record says ungated |
| pull request | `.github/PULL_REQUEST_TEMPLATE.md` | yes | no, refused |
| issue | `.github/ISSUE_TEMPLATE/` | yes | no, refused |
| published doc comments | the language's convention for voice, and this record for which artifact earns one | by that language's tooling, where it exists | partly, `lint:rust` for a Rust doc comment |
| unpublished comments | [An unpublished comment carries what no other location carries](an-unpublished-comment-carries-what-no-other-location-carries.md) | link liveness, and the paths a comment cites | partly, `mise run lint:links` reads an address on the network only in a file a change touches |
| `AGENTS.md` | its last section, *What belongs in this file* | the link in each line, and nothing else | partly, `mise run lint:links` refuses a link that does not reach its target as written, unless its server does not answer in time or answers 503 or 429 |
| `docs/agents/post-pass.md` | its last section, *What belongs in this file* | its links, and nothing else | partly, `mise run lint:links` refuses a link that does not reach its target as written, unless its server does not answer in time or answers 503 or 429 |
| `docs/agents/test-critique.md` | its last section, *What belongs in this file* | its links, and nothing else | partly, `mise run lint:links` refuses a link that does not reach its target as written, unless its server does not answer in time or answers 503 or 429 |
| `docs/agents/claim-walk.md` | its last section, *What belongs in this file* | its links, and nothing else | partly, `mise run lint:links` refuses a link that does not reach its target as written, unless its server does not answer in time or answers 503 or 429 |
| `LANDSCAPE.md` | its last section, *What belongs in this file* | the order of its sections, its length and its links | partly, `mise run lint:links` refuses a link that does not reach its target as written, unless its server does not answer in time or answers 503 or 429 |
| refusal | the header of `scripts/report.sh`, and [a refusal states the rule, why it holds, and where it was found](a-refusal-states-the-rule-why-it-holds-and-where-it-was-found.md) for what it carries | partly, where it was found and whether it names a record | partly, `mise run test:shell` fails on a summary that names a record |
| CHANGELOG | `.config/cliff.toml` | yes, which commit types it renders and the version each one earns | yes, `mise run test:shell` renders it from the register |
| `docs/evidence/` | [a record keeps a copy of the evidence it cites](a-record-keeps-a-copy-of-the-evidence-it-cites.md#decision-outcome) | yes, where each copy sits, which item each caption links, each link in a record to a comment or a CI run on GitHub, and each copy against the source that its name or its link text names | partly, `mise run lint:records` refuses a copy outside the folder of an item, an item with no caption, a caption that links no copy, and a link in a record to a comment or a CI run on GitHub, and nothing checks a copy against its source |

These locations are closed and hold no register.

| closed location | opens when |
|---|---|
| public docs site | Pages opens, and Diátaxis is its register |
| local internals library | something is written into it |
| wiki | never, unless a reader and a register are named first |
| discussions | never, unless a reader and a register are named first |

Nothing here checks whether a register is the right one for its location.
That fails as friction, and a reader reports it.
