## Resolved: the links found 12 of the 21 breaches that a record states

Five audits found 40 breaches. 21 of them broke a rule that a record stated at the pull request's base. The links at that base named the record for 12 of the 21. Two sources reach the other 9: `AGENTS.md` as it is today, and the records that `.template.md` names. The other 19 breaches broke no rule that a record states, so no link to a record can find them.

### Totals

| | breaches |
|---|---:|
| found by the five audits | 40 |
| broke a rule that a record stated at the base | 21 |
| of those, found by `AGENTS.md` at the base | 7 |
| of those, found by a changed file at the base | 10 |
| of those, found by a changed file because the pull request changes the record | 6 |
| of those, found by either link | 12 |
| of those, found by neither link | 9 |
| broke no rule that a record states | 19 |

### The 9 that neither link found

`AGENTS.md` did not exist at the base of three of the five pull requests. [docs(agents): write AGENTS.md, the instructions an agent reads first](https://github.com/kalonji-tools/purba/pull/241) wrote it. 7 of the 9 sit at those bases.

| record | breaches | `AGENTS.md` on `main` today links it | `.template.md` names it |
|---|---:|---|---|
| [purba borrows from Simplified Technical English rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md) | 5 | no | yes, at every base where the record existed |
| [an unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md) | 1 | yes | no |
| [a term belongs to the glossary](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-term-belongs-to-the-glossary.md) | 1 | yes | no |
| [a register belongs to one location](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-register-belongs-to-one-location.md) | 1 | yes | no |
| [an artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md) | 1 | yes | yes |

None of the 5 records names a path. Each binds a kind of text wherever it sits, such as the prose of a record, a comment or a commit body.

### The 19 that no record states

| what was broken | breaches |
|---|---:|
| a sentence that the change made false, or that was false when written | 8 |
| a rule that only `.template.md` states: numbers in a table, a count of the tree, and, before the prose record existed, the active voice and one idea in a sentence | 5 |
| a line or record that says other than its source, a splice, or a ruling that sits on an issue and in no record | 6 |

The map's Notes say the rules are the records only. So an audit of the records misses these 19 by design. The 5 rules that only `.template.md` states are the cost of that choice.

### How this was measured

- A breach is one that an audit reported. What an audit missed is not counted.
- 30 rows come from comments and debriefs on the pull requests. 10 come from the auditing agent's notes, which are not on the tracker.
- The record for each breach is a reading of the breach. Before it was counted, a grep confirmed that the record held the rule at that base.
- A link counts when a file the pull request changed named the record at the base. A changed record counts as naming itself. A file the pull request added had no links at the base.
- Fixture names in the bats files match the link pattern and name no record, so they match nothing.

<details><summary>Every breach</summary>

| pull request | the breach | the record it broke | found by `AGENTS.md` | found by a changed file | how else it is found | source |
|---|---|---|---|---|---|---|
| [make three Confirmations true](https://github.com/kalonji-tools/purba/pull/227) | A passive verb in four added record lines | none: only `.template.md` stated the active voice at this base | no | no | none: the rule is only in `.template.md` | a comment on the pull request |
| [make three Confirmations true](https://github.com/kalonji-tools/purba/pull/227) | Two ideas in one sentence in eight added record lines | none: only `.template.md` stated it at this base | no | no | none: the rule is only in `.template.md` | a comment on the pull request |
| [make three Confirmations true](https://github.com/kalonji-tools/purba/pull/227) | Three table rows counted what the tree holds today | none | no | no | none: the rule is only in `.template.md` | a comment on the pull request |
| [make three Confirmations true](https://github.com/kalonji-tools/purba/pull/227) | A sentence described the record and stated nothing | [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md) | no | no | a read of the whole set | a comment on the pull request |
| [make three Confirmations true](https://github.com/kalonji-tools/purba/pull/227) | A commit body restated two numbers its record holds | [A commit outlives its review](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-commit-outlives-its-review.md) | no | yes: the pull request changes the record | - | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | Comment lines restated a record, the issue or the code | [An unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md) | no | no | a read of the whole set | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | A comment and the issue body told the order of the work | [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md) | no | yes: the pull request changes the record | - | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | Two ideas in one sentence in six added record lines | [Purba borrows from simplified technical english rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md) | no | no | a read of the whole set | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | A passive verb in two added record lines | [Purba borrows from simplified technical english rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md) | no | no | a read of the whole set | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | The avoided word for an issue in a commit body, four test names and the issue body | [A term belongs to the glossary](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-term-belongs-to-the-glossary.md). The record names `_Avoid_` lines; `CONTEXT.md` holds the word | no | no | a grep for the word | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | A commit body restated its diff | [A commit outlives its review](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-commit-outlives-its-review.md) | no | yes | - | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | No section named what the reviewer must decide | [A register belongs to one location](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-register-belongs-to-one-location.md) | no | no | a read of the whole set | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | Three records still said nothing tests the scripts | none: a claim the change made false | no | no | a read of the claims the change touches | a comment on the pull request |
| [run purba's scripts against the shapes they refuse](https://github.com/kalonji-tools/purba/pull/234) | Three more sentences the branch made false | none: a claim the change made false | no | no | a read of the claims the change touches | a comment on the pull request |
| [write AGENTS.md](https://github.com/kalonji-tools/purba/pull/241) | An `AGENTS.md` line ran to 42 words | [Purba borrows from simplified technical english rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md). The record names a 20-word limit for a procedure and says no record is one | no | no | a read of the whole set | the debrief on the pull request |
| [write AGENTS.md](https://github.com/kalonji-tools/purba/pull/241) | An `AGENTS.md` line said less than the record it cites | none: a line that differs from its source | no | no | a read of the whole set | the auditing agent's notes, not on the tracker |
| [write AGENTS.md](https://github.com/kalonji-tools/purba/pull/241) | The supersede line said other than the record it cites | none: a line that differs from its source | no | no | a read of the whole set | a comment on the pull request |
| [write AGENTS.md](https://github.com/kalonji-tools/purba/pull/241) | A reason in the register sat only on a closed issue | none: no record at this base states that a reason links its evidence | no | no | a read of the whole set | the auditing agent's notes, not on the tracker |
| [write AGENTS.md](https://github.com/kalonji-tools/purba/pull/241) | The spec changed in review, and no second part was posted | [An artifact is rewritten until its direction is agreed](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md) | no | yes: the pull request changes the record | - | the auditing agent's notes, not on the tracker |
| [write AGENTS.md](https://github.com/kalonji-tools/purba/pull/241) | The opening said a gate refuses every other rule | none: a claim that was false when written | no | no | a read of the claims the change touches | a comment on the pull request |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | A comment restated the record | [An unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md) | yes | no | - | the auditing agent's notes, not on the tracker |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | Two ideas joined with `, and` in record sentences | [Purba borrows from simplified technical english rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md) | no | no | a read of the whole set | the auditing agent's notes, not on the tracker |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | A count in a sentence | none: only `.template.md` says to put numbers in a table | no | no | none: the rule is only in `.template.md` | the auditing agent's notes, not on the tracker |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | A Considered Option varied the chosen rule | none: a ruling on an issue, in no record | no | no | a read of the whole set | the auditing agent's notes, not on the tracker |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | The Decision Outcome opened in the passive | [Purba borrows from simplified technical english rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md) | no | no | a read of the whole set | the auditing agent's notes, not on the tracker |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | Considered Options told how the work arrived | [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md) | yes | no | - | a comment on the pull request |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | The Downside quoted one tool's message for two tools | none: a claim that was false when written | no | no | a read of the claims the change touches | a comment on the pull request |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | A sentence went false once the record's own rule is applied | none: a claim that was false when written | no | no | a read of the claims the change touches | a comment on the pull request |
| [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) | Two commit bodies said the same thing | [A commit outlives its review](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-commit-outlives-its-review.md) | yes | yes | - | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | A record claim went false after the change | none: a claim the change made false | no | no | a read of the claims the change touches | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | A record linked the issue this pull request closes as open | [A record is rewritten not amended](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-record-is-rewritten-not-amended.md). `.template.md` states it too | yes | yes: the pull request changes the record | - | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | The new record left out a cost the spec named | none: a record that differs from its spec | no | no | a read of the whole set | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | New rows split earlier evidence from its paragraph | none: a splice, in no record | no | no | a read of the whole set | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | A count of lines in a sentence | none: only `.template.md` says to put numbers in a table | no | no | none: the rule is only in `.template.md` | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | `, and` joins, a passive with a known agent, and an opening gerund | [Purba borrows from simplified technical english rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md) | no | yes: the pull request changes the record | - | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | A `_typos.toml` comment restated the record its header names | [An unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md) | yes | yes | - | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | The glossary record's collision row went false after the sweep | none: a claim the change made false | no | no | a read of the claims the change touches | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | A Confirmation said nothing checks this and then named a gate | none: a claim the change made false | no | no | a read of the claims the change touches | a comment on the pull request |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | A post pass reported an edit never pushed | [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md) | yes | yes: the pull request changes the record | - | the auditing agent's notes, not on the tracker |
| [rewrite each word the glossary avoids](https://github.com/kalonji-tools/purba/pull/271) | A Downside edit sat inside the Decision Outcome, and the body did not list it as drafted | [The person owns the decision outcome](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/the-person-owns-the-decision-outcome.md) | yes | yes | - | the auditing agent's notes, not on the tracker |

</details>

Assisted-by: Claude:claude-opus-5-5
