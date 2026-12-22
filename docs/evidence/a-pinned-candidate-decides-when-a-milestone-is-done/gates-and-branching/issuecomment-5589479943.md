## Resolution

⚠️ **The measurement moved the problem off size.** The body's framing — *"architecturally significant PRs too large to review"* — is true and is not the mechanism.

| | oxitest, 859 merged PRs |
|---|---|
| base branch | **`main` for all 859. Zero feature branches ever existed.** |
| size | median **159**, p90 **1,109**, p99 **7,437**, max 304,266 (graphify added then purged) |
| `#2031` | **6,720** confirmed — 1,754+ / 4,966− |
| **PR lifetime** | <200 lines mean **1.5 h** · 200–1k **1.8 h** · **>1k lines mean 4.0 h**, max 46 h |
| **zero review events** | **770 of 859 — 89.6%** |
| all review events | 495: **481 `COMMENTED`, 14 `APPROVED`** |
| `feat!` breaking markers | 21 of 2,129 commits — **1%** |

**A >1,000-line PR existed for four hours. A 159-line PR was equally unread.** No size cap set anywhere would have caught what mattered, because **nothing ever required that a person had read anything.**

⚠️ **Provenance cannot be reconstructed from this history, and that is a scaffold problem, not bookkeeping.** Three candidate discriminators, all failed: the **GitHub account is shared** (493 of 495 review events are `snregales`, which is also the agents' account); the **`Assisted-by:` trailer** is on 1,803 of 2,129 commits — 84.7%, inconsistently applied, so absence proves nothing; **`Co-authored-by:` is 0**. The map's premise is that *learning Rust is a co-equal output* — and after four months and 2,129 commits, **"how much Rust did the human write?" is unanswerable.** No later decision can recover it.

One more, bearing on question 3: of 89 commits touching `docs/adr/`, **61 — 69% — touch no code at all.** The record and the change it describes were written in different commits. That is the mechanical root of the drift ADR-0009 names in its own text, and it is why "touches an ADR" is useless as a routing signal today — it fires on documentation and misses the architecture.

## Answers to the five

1. **Branching model.** [#16](https://github.com/kalonji-tools/purba/issues/16) already fixed the units; this fixes the mechanic. **Milestone→`main` is a rebase that introduces zero new diff** — every commit in it was gated at feature→milestone, so nothing new is there to comprehend and **no gate belongs at that merge**. ⚠️ **This dissolves the ticket's stated tension rather than managing it: the largest diff is never a *new* diff.** A squash was refused — it discards the reviewed units, the one artifact the gate produces. ⚠️ **Zero feature branches have ever existed here, so none of this is validated by experience.**
2. **Size cap — none.** Reviewability is the number of independent decisions, not lines: a signature change across 500 files is one decision; 55 lines across scopes is several. **The explain-back gate is itself the cap** — the reviewable size is the size the human can explain back, self-limiting the way the Y-statement is in [#7](https://github.com/kalonji-tools/purba/issues/7). A number in CI is the shape of thing that cost 8,929 lines for two fires.
3. **Architectural significance is *declared*, not detected.** A change is architecturally significant **iff it adds or changes a decision record**, and CI routes on `docs/decisions/` being touched. Every detector measured fails: `feat!` fires on 1%, "touches an ADR" is 69% docs-only, size is question 2's rejected instrument. Companion rule closing the drift: **a PR touching a decision record must also touch code** — a gate; **a PR touching code may be asked whether it needs a record** — a suggestion only, per `oxitest#2205`'s *a detector good enough to suggest is not thereby good enough to gate*. ⚠️ **Named false negative: a change can be architecturally significant and touch no record, and nothing mechanical will catch that.**
4. **The explain-back artifact is the decision record itself.** The human writes the Y-statement, or the change does not merge. Two artifacts collapse into one, and the model closes on itself: [#7](https://github.com/kalonji-tools/purba/issues/7) made a decision one sentence, and question 3 above made *touching that sentence* the definition of significant. You cannot write *"facing `<concern>`, accepting `<downside>`"* about a change you have not understood. **On failure the change does not merge and the remedy is teaching, not a waiver.** ⚠️ **This is the one gate that can block indefinitely, and a gate the human can fail on their own project is one they can also quietly delete** — that it costs a single sentence is what makes it survivable.
5. **What the model may decide alone.** Currently everything: 89.6% of merges unreviewed, 14 approvals in 859. ⚠️ **Agents and the human take separate GitHub identities — this is load-bearing, because while they share an account "a human approved this" is not a checkable fact and every rule built on it is decoration.** Then scope the requirement narrowly: **human approval on PRs that touch a decision record**, roughly one in ten. Requiring it on everything is how oxitest got here — it did, found the human was the bottleneck across 859 PRs, and set `required_approving_review_count` to **0**, which is worse than never having had it.

## Also decided

- **Git author identity is the provenance record.** Not a trailer (84.7% and unreliable), not a label (`ready-for-human` records intent before the work, not fact after it). Agents commit as their own account, the human as themselves, and `git log --author` answers the question forever — which turns the co-equal learning output into a number that can be graphed, and therefore falsified.
- **For human-authored work the gate inverts.** The explain-back gate is vacuous when the human wrote the code. Instead **the agent explains the change back to the human, and a mismatch is the signal** — the same mechanism pointed the other way, so the model has exactly one comprehension mechanism rather than two. It also gives the teacher agent's post-review slot something concrete to produce. The lane is real: **`ready-for-human` on 149 of 1,317 issues, 117 completed.**

## Spun out

⚠️ **The pipeline is not decided here.** *"Which of the 11 stages survive"* was put as gates-versus-stages and the answer is **a combination of stages, enforcement and gates** — each does something the others cannot. Too large to settle alongside the gates, so it is [What replaces the 11-stage pipeline?](https://github.com/kalonji-tools/purba/issues/21), blocked by this ticket. It carries the measurement: **11 stages, 2 mechanically enforced, 0 gating comprehension.**
