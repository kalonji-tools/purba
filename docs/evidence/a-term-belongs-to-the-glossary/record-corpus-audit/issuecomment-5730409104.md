## The corpus read as one entity, `main` at `95afa34`

The previous comment read each record against the tree. This one reads the records against each other, and the result is different in kind. **Every record is individually sound. Nothing maintains the relationships between them, and every cross-record failure this ticket has found sits exactly on a relationship nothing maintains.** The corpus is 14 well-formed records and no mechanism that treats them as a set.

Four questions, answered in order.

---

## 1. Are the decisions finished, or at least queued?

**Two of fourteen Confirmations are live.** The rest are owed, and they are owed in four different ways that nothing distinguishes.

| Confirmation state | records | which |
|---|---:|---|
| live and enforcing | **2** | `significance-is-declared-not-detected` routing half, `liability-is-recorded-from-the-act-that-makes-it-true` |
| partly live | 1 | `an-outside-contribution-is-applied-not-merged`, where the refusal is live and the script is unchecked |
| owed to an **open** ticket | 5 | `a-location-inherits-its-readers`, `an-actor-is-what-it-does-not-what-it-is`, `a-record-is-rewritten-not-amended`, `purba-meets-the-next-trait-solver-before-it-stabilizes`, `an-artifact-is-rewritten-until-its-direction-is-agreed` |
| owed to a **closed** ticket | 1 | `an-unpublished-comment-carries-what-no-other-location-carries` |
| owed to **nothing** | **4** | `a-commit-outlives-its-review`, `the-crate-carries-an-rlib`, `mise-names-every-tool-version`, `purba-parses-python-with-ruff` |
| inherits another record's | 1 | `a-register-belongs-to-one-location` |

⚠️ **`a-commit-outlives-its-review` states its own abandonment.** Its Confirmation carries eight rows, ends *"Every decidable row is unchecked. No ticket owns any of them"*, and no ticket has appeared since.

⚠️ **`an-unpublished-comment-...` points at a closed ticket for work that has not happened.** #112 closed having changed four lines of that record. The link gate is still not wired, and no successor issue exists.

### Three records state a blocker that has cleared

| record | what it says | measured today |
|---|---|---|
| `a-record-is-rewritten-not-amended` | the linter ticket *"is blocked on these records existing to lint"* | #45's live blocker is **#41**. The records exist |
| `an-artifact-is-rewritten-...` | `AGENTS.md` is owed by a ticket *"blocked on this record"* | **#46 is fully unblocked.** All three blockers closed |
| `purba-meets-the-next-trait-solver` | the quality workflow *"is blocked by this one"* | **#36's live blockers are #40 and #41.** This record merged |

**#39, #46 and #85 are unblocked and runnable today, and three records still describe them as waiting.**

### The critical path is one chain, and its head is free

```
#39 mise substrate   (unblocked)
  └─ #40 justfile ─┐
  └─ #41 prek ─────┴─ #36 quality workflow  ← 3 records' Confirmations
                   └─ #45 record linter     ← the meta-record's Confirmation
```

⚠️ **#39 is the single unblocked head that releases four of the twelve owed Confirmations.** Nothing in the corpus says so, because no record links #39 except one.

---

## 2. Do they contradict one another?

**One outright contradiction, and it is new.**

| record | what it says about `.github/PULL_REQUEST_TEMPLATE.md` |
|---|---|
| `a-register-belongs-to-one-location` | names it as the register, `decidable: yes` |
| `an-unpublished-comment-...` | *"until `.github/PULL_REQUEST_TEMPLATE.md` is written"* |

The second is right, the file is absent, and **#86 already owns it.** Neither record names #86.

**One record contradicts the live configuration**, which the previous comment covers: `significance-is-declared-not-detected` says every non-record pull request is unrouted, against 18 of 18 merged pull requests carrying an approval.

**One record was falsified by a sibling**, which is finding 12: the ruff record's Downside argues a toolchain pin must move with the parser's MSRV, and `rust-toolchain.toml` is deleted.

⚠️ **Three failures, three different mechanisms, and the corpus distinguishes none of them.** A record can be wrong against the tree, wrong against the configuration, or wrong because another record merged. Only the first is even potentially mechanical.

---

## 3. How well do they work together?

This is the finding I did not expect. **The link graph explains the failures.**

| record | linked from | links out |
|---|---:|---:|
| `a-record-is-rewritten-not-amended` | **4** | 1 |
| `a-register-belongs-to-one-location` | 3 | 5 |
| `a-commit-outlives-its-review` | 3 | 3 |
| `a-location-inherits-its-readers` | 3 | 1 |
| `liability-is-recorded-from-the-act` | 2 | 3 |
| `an-actor-is-what-it-does` | 2 | 1 |
| `an-unpublished-comment-...` | 1 | 5 |
| `an-artifact-is-rewritten-...` | 1 | 3 |
| `an-outside-contribution-...` | 1 | 1 |
| `mise-names-every-tool-version` | 1 | **0** |
| `purba-parses-python-with-ruff` | 1 | **0** |
| `significance-is-declared-not-detected` | 1 | **0** |
| `the-crate-carries-an-rlib` | 1 | **0** |
| `purba-meets-the-next-trait-solver` | **0** | 1 |

**The ten records about how the project writes things down form a connected graph. The four about purba's technology sit at its edge.** Three of them cite no record at all, and the fourth cites one record and is cited by none.

⚠️ **Both cross-record failures sit on a missing edge, and the graph predicted them.**

| failure | the missing edge |
|---|---|
| the ruff Downside falsified by the channel decision | `purba-parses-python-with-ruff` links neither `mise-names-every-tool-version` nor `purba-meets-the-next-trait-solver`, and its Downside argues about the toolchain |
| the false routing claim | `significance-is-declared-not-detected` is the one record about the ruleset that links no other record about the ruleset. `liability` and `an-outside-contribution` link each other |

**This is a predictor, not a metaphor.** Two records that reason about one mechanism and do not link it are where the next falsification lands. The corpus has two such pairs standing:

| the pair with no edge | the mechanism both reason about |
|---|---|
| `the-crate-carries-an-rlib`, `mise-names-every-tool-version` | a quality workflow that does not exist, and which tool runs inside it |
| `a-location-inherits-its-readers`, `an-unpublished-comment-...` | the set of tracked files, which one binds to actors and the other feeds to a link checker |

### The mechanism behind the stale owners

A record names its owning ticket in two ways, and **the failure mode follows the way.**

| how the record names its owner | records | what went wrong |
|---|---:|---|
| a titled link | 4 | #112 closed without doing the work, and nothing touched the record |
| bare prose, no link | 1 | #37 closed, #41 became the blocker, and nothing could have noticed |

⚠️ **`a-record-is-rewritten-not-amended` is the one record that names its owner in prose, and it is the one whose owner drifted invisibly.** Its own rule, *"issue numbers never appear in record prose"*, is why. Under your accepted reading a titled link is not a citation, so **that record may link #45 and the drift becomes visible.**

---

## 4. The bigger picture

### The corpus decides how the project writes, and almost nothing about what it builds

| what the record decides | records |
|---|---:|
| how the project writes things down | **10** |
| the toolchain and environment | 2 |
| purba itself | **2** |

⚠️ **No record decides anything about running tests.** Not collection, not fixtures, not the plugin protocol, not the command line, not reporting. A `stem`, whose mindset this corpus itself defines as *"I do not know this part of purba, and I need footing"*, reads every record and learns how commits are written.

This is a stage rather than a defect, and `README.md` says so: *"This is a standing scaffold and holds no product code."* ⚠️ **No record says it.** The corpus gives a cold reader no way to tell a decision that is deferred from one that was never needed.

### The corpus can no longer be read in one sitting

`a-record-is-rewritten-not-amended` exists so a record is *"trustworthy on one reading"*, and `.template.md` targets *"under three minutes to read."*

| | words | at 238 wpm |
|---|---:|---:|
| the whole corpus | **16,380** | **69 min** |
| the longest record | 2,315 | 9.7 min |
| median record | 1,086 | 4.6 min |
| records inside the three-minute target | **1 of 14** | |

**Length is growing monotonically, and the trend is the thing.**

| merged | records | mean words |
|---|---:|---:|
| 2026-09-11 | 5 | 829 |
| 2026-09-13 | 2 | 1,071 |
| 2026-09-14 | 2 | 1,179 |
| 2026-09-16 | 2 | 1,653 |
| 2026-09-17 | 1 | **2,315** |

⚠️ **This is the prototype failure the meta-record was written to prevent, arriving by a different route.** That record's Downside names the risk exactly: *"the structural cap is gone ... so the 1,226-line record can happen again."* It is not one record breaking its container. It is fourteen, each defensible, summing past what any reader will read.

### A live gate that no record decides

Three workflows run on this repository. **CodeQL is one of them, and no record mentions it.**

| mechanism | the record that decides it |
|---|---|
| `CODEOWNERS` and `protect-main` | `significance-is-declared-not-detected`, `liability-is-recorded-from-the-act` |
| `sign.yml`, `origin.yml` | `liability-is-recorded-from-the-act` |
| **CodeQL** | ⚠️ **none** |

⚠️ **CodeQL is configured in repository settings, so no audit that reads files can find it.** #62 moves protection configuration into the repository, and it names no record and no record names it.

### Six open tickets will change a record, and no record names them

| ticket | the record it changes |
|---|---|
| #63 free-threaded wheels | `mise-names-every-tool-version`, which assumes abi3 |
| #96 the Decision Outcome rule | `significance-is-declared-not-detected` |
| #113 which tools `mise.toml` names | `mise-names-every-tool-version` |
| #62 protection configuration in the repository | `significance-...`, `liability-...` |
| #86 the pull request register | `a-register-belongs-to-one-location` |
| #108 shell out of the workflow files | `liability-...`, `an-outside-contribution-...` |

**Ownership is recorded in one direction only.** A record may name its ticket. A ticket that will invalidate a record names nothing, and the record cannot know it is about to be wrong.

---

## What this suggests, and what I did not measure

**One check is decidable, costs little, and catches a live defect today: every ticket a record links must be open.** It fails on `an-unpublished-comment-...` right now. It belongs to #45 and it is stronger than the path check, which measured 19% precise.

**Two questions this audit cannot answer and should hand on.**

1. **What is the corpus's reading budget, and what happens when it is spent?** The three-minute target is per record, and no rule governs the set. At the current rate the corpus passes two hours inside a month.
2. **Does a record declare which other records its costs depend on?** Nothing does today, and both cross-record failures would have been caught by it. It is the missing half of the exception rule, which already requires a general record and its exception to link each other.

⚠️ **One claim I could not verify.** #96 states the Decision Outcome rule lives *"`signoff.yml` only. Nowhere in `docs/decisions/`"*. Both halves are wrong: the file is `sign.yml`, and the rule is `significance-is-declared-not-detected` line 48, *"The human writes the Decision Outcome, or the change does not merge."* That ticket's `Decide` list is built on the premise that the rule is unrecorded.

Assisted-by: Claude:claude-opus-5
