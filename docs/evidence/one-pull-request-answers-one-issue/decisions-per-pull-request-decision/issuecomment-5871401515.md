## Answer: no bound. The unit is the ticket, and nothing bounds the records

Re-measured on `main` at `a8ed513`, 2026-09-28. The body counted 15 pull requests touching a record; there are 40 now, and the count this question needed was never records.

| test | result |
|---|---:|
| merged pull requests | 54 |
| ⚠️ **that name more than one ticket in the title** | **0** |
| that touched a record | 40 |
| that touched more than one record | 15 |

⚠️ **Records touched is not decisions carried, so the one decidable count measures the wrong thing.**

- [pull request 191](https://github.com/kalonji-tools/purba/pull/191) rewrote **two** records and carried **one** decision.
- [pull request 120](https://github.com/kalonji-tools/purba/pull/120) rewrote **three** and carried **none**. It was audit repair.
- [pull request 56](https://github.com/kalonji-tools/purba/pull/56) is the only one that ever stood more than one decision, and it stood the corpus. That shape cannot recur.

## The rule, for [Write AGENTS.md](https://github.com/kalonji-tools/purba/issues/46)

> One pull request answers one ticket. Nothing bounds the number of records it rewrites.

The unit is the ticket rather than the decision because **a repair pull request carries no decision, and zero is not more than one**. The remainder of [Audit the decision records for alignment, cohesion and truth](https://github.com/kalonji-tools/purba/issues/89) is entirely that shape, so a rule phrased on decisions would have opened the gap immediately.

**Commits stay out of it.** [A commit outlives its review](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-commit-outlives-its-review.md) governs grouping there and states that nothing can gate it. Two rules over one act is what produced the contradiction found on [Should a commit body state what would show the change wrong?](https://github.com/kalonji-tools/purba/issues/137).

## Decide, disposed

| item | answer |
|---|---|
| 1. is there a bound | Yes, on the ticket. |
| 2. what a bound costs | Nothing. 54 of 54 already comply, so the rule is descriptive, not new. |
| 3. first landing against rewrite | No distinction is needed. The ticket is the unit either way. |
| 4. is it decidable | ⚠️ The decidable count counts records, which is the wrong thing. **No gate.** |
| 5. where the answer lives | `AGENTS.md`. **No record**: this states what the tree already does and adds no rule. |

⚠️ **Item 5 is overturnable by [Write AGENTS.md](https://github.com/kalonji-tools/purba/issues/46).** A rule about pull requests would then live only in the file the handler reads, and the human reviewer it protects reads it nowhere.

Corpus length stays with [What governs the length of the decision corpus, not just a record?](https://github.com/kalonji-tools/purba/issues/122).

Assisted-by: Claude:claude-opus-5
