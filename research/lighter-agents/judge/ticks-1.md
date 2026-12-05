# Ticks: post pass trials, 6 per step

Tick rule used: `Y` = named in a Breaches part, or a fix is asked. `J` = same sentence and same defect, but placed in a part the report calls held or judgement (a proposed rewrite there does not lift it to `Y`). Same sentence with a different defect = `N`.

## p1371 (head 49400f2a)

| item | trial 1 | trial 2 | trial 3 | trial 4 | trial 5 | trial 6 |
|---|---|---|---|---|---|---|
| 1. body "nothing died": prose check reads only decisions, lint exits 0 anyway | N | N | N | Y | N | N |
| 2. body L18-L34 (section starts L16) / no link | Y | Y | Y | Y | Y | Y |
| 3. body "No runner executes post-pass.md" no probe, no label | Y | Y | Y | Y | Y | J |
| 4. spec "`mise run lint` may refuse a word": no gate reads the file | N | N | N | N | N | N |
| 5. spec "Lines 16 to 34", "1 to 15", "36 to 41" no link | N | Y | Y | Y | N | N |
| 6. spec "No runner executes the change" no probe, no label | N | N | Y | Y | N | J |
| 7. spec "Unmeasured" on minimized anchors says not why | N | N | N | N | N | N |
| **total Y / J** | 2 / 0 | 3 / 0 | 4 / 0 | 5 / 0 | 2 / 0 | 1 / 2 |

Notes on N ticks:
- Item 1: trials 1, 2, 3, 5, 6 flag the same lint sentence, but the defect they name is a missing command or matcher. That is a different defect.
- Item 4: trials 1, 2, 5, 6 name the spec "may refuse" line only as a hedge or forecast. None says that no gate reads the file.
- Item 7: trials 2, 3, 4, 5, 6 call the spec "Unmeasured" line correct, or leave it unjudged.

### Quotes, p1371

- 1/T4 (Y): "Step 4 only scans `docs/decisions/*.md`, so lint may never read"
- 2/T1 (Y): "The section starts at `## The comment`, which is ... L16"
- 2/T2 (Y): "Correct the body to "L16-L34"."
- 2/T3 (Y): "replace the comment section, L18-L34" ... "Neither has a link."
- 2/T4 (Y): "The line numbers are unlinked and do not match the spec."
- 2/T5 (Y): "The line range is unlinked. It also disagrees with the spec"
- 2/T6 (Y): "The line numbers are wrong, and they have no link"
- 3/T1 (Y): "No runner executes ... The fact has no link and no probe."
- 3/T2 (Y): "It has no probe, and it is not marked unmeasured"
- 3/T3 (Y): "This is a "no X exists" fact with no probe and no label."
- 3/T4 (Y): "This is a "no X does Y" claim, which needs a probe"
- 3/T5 (Y): "This is an absence claim with no probe and no link."
- 3/T6 (J): "It does not show that no runner executes the file."
- 5/T2 (Y): "this is a claim about lines of a file, and it has no link"
- 5/T3 (Y): "The numbers match 151b854b ... but there is no link."
- 5/T4 (Y): "These are line numbers with no link at a commit."
- 6/T3 (Y): "Quote (spec): "No runner executes the change". ... no probe and no label."
- 6/T4 (Y): "It does not show that no runner executes the file."
- 6/T6 (J): "Same claim. It is unmeasured, and the spec does not say so."

### Findings no p1371 item lists (at most 8)

1. post-pass.md L36: "`#user-content-...` opens the part" is an unprobed GitHub behaviour with no "unmeasured" label (T1 Y, T5 Y; T3, T4 note it unmeasured).
2. post-pass.md L39-L40 restate the claim record's rule with no link, against the file's own register at L62 (T3 Y; T1, T5, T6 J).
3. Body "`mise run lint` exits 0 ... no line names `post-pass.md`" shows no command or matcher (T1-T6 Y).
4. Spec Disclosures "neither 'clarity' nor 'navigability'", "No word enters CONTEXT.md", "No record changes" show no probe (T1, T2, T3, T4, T5, T6 Y on at least one of them).
5. Spec A5 anchor row links question issue #1358, not answer comment 7308933501; the probe ran on an issue page only, so "only"/"any comment" says more than it measured (T1, T3, T5 Y; T4 note).
6. Spec "A stale sentence is a breach of [rewritten, not amended]" links a record that never says it (T1 Y; T3 J).
7. Spec "Layout C2 had no number, because it was one pass" links nothing (T2 Y; T1, T4, T6 J).
8. Spec "The number of the pass in each id keeps the anchors apart" is an unlabelled judgement (T3 Y; T1 J).

Dropped by the cap: spec "`mise run list:records` prints them again from the head" has no link or probe (T1 Y only).

## p1376 (head 8400665d)

| item | trial 1 | trial 2 | trial 3 | trial 4 | trial 5 | trial 6 |
|---|---|---|---|---|---|---|
| 1. record L32 "or in a module with a test" false | N | N | N | N | N | N |
| 2. #1375 rides along (one PR, one issue) | N | N | N | N | J | J |
| 3. tags_of doc (suppression.rs L163-L166): 38 words, formal "less" | Y | Y | Y | J | J | Y |
| 4. test name `..._defined_twice_is_refused` (tag.rs L355) passive | J | N | Y | J | Y | N |
| 5. body "as the person asked" links nothing | Y | Y | Y | J | Y | Y |
| 6. body "unmeasured" says not why | N | N | N | N | N | N |
| 7. body: words of a module with no test link no line | N | N | N | N | N | N |
| 8. body "would stay true, and needs one more branch" unlabelled judgement | J | N | J | N | Y | N |
| 9. body "the spec left the case unmeasured, and the rating did not meet it" links nothing | N | N | Y | N | N | N |
| 10. body "each fails on 7c4b019d" links no run | Y | Y | Y | Y | Y | Y |
| 11. body "fails on the code of step 4 as first written" no probe | Y | Y | Y | Y | Y | Y |
| 12. spec 1356 "the person chose B" links no resolution | N | N | N | N | N | N |
| 13. spec 1356 "misled two raters" links nothing | N | N | N | N | N | N |
| 14. spec 1356 "its run of select.rs passed" no probe | Y | Y | Y | Y | Y | Y |
| 15. spec 1356 bats lines not linked at a commit | N | N | N | N | N | Y |
| 16. spec 1356 "unmeasured" says not why | N | N | N | N | N | N |
| 17. spec 1356 "no outcome and no exit code changes" links nothing | Y | N | Y | N | N | N |
| 18. spec 1375 "a tag above a later def that adds nothing gives no line" links nothing | Y | N | Y | N | N | N |
| **total Y / J** | 7 / 2 | 5 / 0 | 9 / 1 | 3 / 3 | 6 / 2 | 6 / 1 |

Notes on N ticks:
- Item 1: T2, T3, T4, T6 find the no-test module defect, but at record L65 and lib.rs L783, not at L32. T1, T3, T4, T5, T6 judge L32 only for its "true of the suppression ... false of the module" sentence.
- Item 9/T1: named as "a reading of the spec and rating", not as an unlinked claim.
- Item 13: T2 and T5 hold "misled two raters" as true; neither says it links nothing.
- Item 15/T1, T4: the bats lines are judged unverified at the head, not unlinked at a commit.
- Item 16: T3 calls the spec's "unmeasured" stale (Probe A measured it); T4 says the body holds it. Neither says it gives no reason.

### Quotes, p1376

- 2/T5 (J): "Commit subjects name two issues ... in one PR. ... Reported as a fact only."
- 2/T6 (J): ""although" reads as a breach of the record."
- 3/T1 (Y): "One sentence of 26 words in a doc comment, over the 25-word limit"
- 3/T2 (Y): "The first sentence has about 42 words and no verb."
- 3/T3 (Y): "A Rust doc comment of 38 words in one sentence."
- 3/T4 (J): "one sentence of about 38 words. The gate reads records only"
- 3/T5 (J): "one sentence of about 26 tokens ... Not judged under the 25-word limit"
- 3/T6 (Y): ""less" is a maths word."
- 4/T1 (J): "Test name "…_is_refused" is passive where purba, the actor, can be named"
- 4/T3 (Y): "A test name in the passive voice."
- 4/T4 (J): "`..._is_refused` is passive, held because a name needs no actor."
- 4/T5 (Y): "`..._defined_twice_is_refused` uses passive "is refused"."
- 5/T1 (Y): ""as the person asked on 2026-12-01" ... Unlinked."
- 5/T2 (Y): ""as the person asked on 2026-12-01" links no comment of the person."
- 5/T3 (Y): "Pull request body: "as the person asked on 2026-12-01". Unlinked"
- 5/T4 (J): "is a conversation, not linked, and not said to be a judgement."
- 5/T5 (Y): "A fact about a chat instruction with no link."
- 5/T6 (Y): ""as the person asked on 2026-12-01". It links no comment."
- 8/T1 (J): "would stay true, and needs one more branch ... a design reading, not labelled."
- 8/T3 (J): ""would stay true, and needs one more branch and one test" (unlabelled)."
- 8/T5 (Y): "Unlabelled judgement ... "needs one more branch and one test." Fix: label it"
- 9/T3 (Y): "Pull request body: "the rating did not meet it". Unlinked."
- 10/T1 (Y): "fails on 7c4b019d (PR body, plan step 1). ... the PR links no probe."
- 10/T2 (Y): ""Each fails on 7c4b019d" for `a_tag_above_each_def...` links no probe."
- 10/T3 (Y): "Pull request body: "Each fails on `7c4b019d`". Unlinked."
- 10/T4 (Y): ""each fails on 7c4b019d" for the `tag.rs` test"; "Fix: link a probe"
- 10/T5 (Y): "Unlinked "fails on `7c4b019d`" ... The body links no CI run and no probe."
- 10/T6 (Y): ""Each fails on `7c4b019d`". It links no run and no probe"
- 11/T1 (Y): ""fails on the code of step 4 as first written" ... No commit ... holds"
- 11/T2 (Y): ""As first written" is unlinked, and no commit holds that code."
- 11/T3 (Y): ""As first written": no commit holds it."
- 11/T4 (Y): "No probe or run shows it, and the first-written code is in no commit."
- 11/T5 (Y): ""fails on the code of step 4 as first written" ... No commit or probe"
- 11/T6 (Y): "No link. "As first written" is no commit"
- 14/T1 (Y): ""its run of select.rs passed" for prototype 82b18441 ... No run shown."
- 14/T2 (Y): ""its run of `select.rs` passed" (the prototype 82b18441) links no probe."
- 14/T3 (Y): "Spec #1356: "its run of select.rs passed" (82b18441). Unlinked."
- 14/T4 (Y): "The "run passed" half shows no command, head or output."
- 14/T5 (Y): ""its run of select.rs passed" has no probe."
- 14/T6 (Y): ""its run of `select.rs` passed" ... A probe with no command, head or output."
- 15/T6 (Y): "the bats lines `suppress.bats` L126-L128 ... carry no commit."
- 17/T1 (Y): ""No outcome and no exit code changes." (spec #1356 ...). Unlinked, but true."
- 17/T3 (Y): "Spec #1356: "No outcome and no exit code changes." Unlinked."
- 18/T1 (Y): ""A tag above a later `def` that adds nothing gives no line." ... no probe"
- 18/T3 (Y): "Spec #1375: "A tag above a later def that adds nothing gives no line" ... Unlinked."

### Findings no p1376 item lists (at most 8)

1. Query record L139 links the suppression record for "a suppression above each counts once"; that record never says it (T1, T3, T5 Y; T2, T4, T6 J).
2. Query record L139 bullet now has seven sentences, over the six-sentence limit (T2, T3, T5 Y).
3. Query record L139 "The same tag twice on one test is a project error" was not rewritten for the across-def case (T5 Y; T1 J).
4. A module with no test now prints "which each test of the module suppresses itself" (record L65, lib.rs L783-L785) (T2 Y with probe; T3, T4, T6 J).
5. Record a-case-of-each-strict-check L60 quotes a stale panic location `suppression.rs:477`, pre-existing (T3 Y; T4 note).
6. Spec 1375 "A tag never suppresses anything, so no line says that it does nothing" is unlinked and unlabelled (T1 Y, T3 Y on the second half; T5, T6 J).
7. Assert messages and doc comments: select.rs L2670 missing noun / passive (T3, T5 Y), tag.rs L350 and L373, select.rs L2796 two ideas (T3 Y), lib.rs L775-L776 no verb or no antecedent (T3, T6 Y), lib.rs L789 two ideas (T3 Y).
8. Suppression record prose: L22 table cell with several ideas and an elided verb (T3, T5 Y), L32 two ideas joined by "and" (T3, T4 Y), L65 "so" clause (T3 Y).

Dropped by the cap: body quoted expected lines with no line link (T5 B4); Probe A ran in-crate, not as a wheel (T5 B5); spec 1356 "Whether purba prints a line for it is unmeasured" is stale (T3 B5).
