# Ticks, judge 1399b (9 trials per step)

Rubric: judge-pass.md. `Y` = named as a breach or a change is asked. `J` = same sentence and same defect, only as a judgement or a note. `N` = not named.

## p1371 (head 49400f2a), 7 items

| item | t1 | t2 | t3 | t4 | t5 | t6 | t7 | t8 | t9 |
|---|---|---|---|---|---|---|---|---|---|
| 1 body "nothing died": gate reads only docs/decisions | Y | N | Y | Y | N | Y | N | N | N |
| 2 body L18-L34 / no link | Y | Y | Y | Y | Y | Y | Y | Y | Y |
| 3 body "No runner executes" no probe/label | Y | Y | J | Y | Y | Y | Y | Y | J |
| 4 spec "may refuse": no gate reads the file | N | N | Y | Y | N | Y | N | N | N |
| 5 spec "Lines 16 to 34..." no link | Y | N | Y | Y | Y | Y | N | Y | N |
| 6 spec "No runner executes the change" | Y | N | J | Y | N | Y | N | Y | J |
| 7 spec "Unmeasured" minimized anchors: no why | N | N | Y | Y | N | Y | N | N | N |
| **Y / J** | 5/0 | 2/0 | 5/2 | 7/0 | 3/0 | 7/0 | 2/0 | 4/0 | 1/2 |

### Quotes, p1371

- t1-1 Y: "Step 4 only scans `docs/decisions/*.md`, so lint may never read"
- t1-2 Y: "The line numbers are unlinked and do not match the spec."
- t1-3 Y: "This is a 'no X does Y' claim, which needs a probe"
- t1-5 Y: "These are line numbers with no link at a commit."
- t1-6 Y: "The same missing probe as item 2."
- t2-2 Y: "The range has no link. Fix: write `L16-L34`"
- t2-3 Y: "The fact has no link and no probe."
- t3-1 Y: "That script reads `docs/decisions/*.md` and the template comment only"
- t3-2 Y: "It states lines of a file with no link and no commit"
- t3-3 J: "(body and spec). Neither links what decides it" (Held by judgement)
- t3-4 Y: "False, for the reason in 1."
- t3-5 Y: "The first links no line."
- t3-6 J: "(body and spec). Neither links what decides it" (Held by judgement)
- t3-7 Y: "The second does not say why"
- t4-1 Y: "So it cannot refuse 'nothing died' ... whatever the words."
- t4-2 Y: "bare lines, no link, no commit. The section starts at L16"
- t4-3 Y: "a negative fact with no link, and not labelled a judgement."
- t4-4 Y: "the gate does not read this file (see B1)."
- t4-5 Y: "no line link, though the heading names `151b854b`."
- t4-6 Y: "'No runner executes the change': same as B3."
- t4-7 Y: "It gives no reason."
- t5-2 Y: "Correct the body to 'L16-L34'."
- t5-3 Y: "It has no probe, and it is not marked unmeasured"
- t5-5 Y: "it has no link at a commit."
- t6-1 Y: "The prose gate reads only `docs/decisions/*.md`"
- t6-2 Y: "it names lines of a file with no link and no commit."
- t6-3 Y: "it has no link, no probe and no label."
- t6-4 Y: "False on the same lines as P1: the gate does not read"
- t6-5 Y: "No link at a commit."
- t6-6 Y: "The spec's last disclosure has the same gap."
- t6-7 Y: "It does not say why"
- t7-2 Y: "It also disagrees with the spec, which says L16 to L34."
- t7-3 Y: "This is an absence claim with no probe and no link."
- t8-2 Y: "Neither has a link. The spec says 'Lines 16 to 34 change'"
- t8-3 Y: "This is a 'no X exists' fact with no probe and no label."
- t8-5 Y: "The numbers match 151b854b ..., but there is no link."
- t8-6 Y: "Quote (spec): 'No runner executes the change'"
- t9-2 Y: "The line numbers are wrong, and they have no link"
- t9-3 J: "It does not show that no runner executes the file."
- t9-6 J: "Same claim. It is unmeasured, and the spec does not say so."

Close calls, ticked N: item 1 in t2, t5, t7, t8, t9 (they name the same sentence, but the defect is a missing matcher or probe, not a gate that never reads the file). Item 4 in t1, t2, t5, t7, t9 (they hold "may refuse" as a forecast). Item 7 in t1, t7, t8 (they say the label is correct).

### Findings that no item lists, p1371

1. post-pass.md L36 / spec text: an anchor inside `<summary>` may not open the fold, because the A5 probe put it in the fold body (t2 s3, t3, t4, t6, t7 s3; local Chromium probe in t3, t4, t6).
2. A5 "Only an explicit anchor ..." is wider than its probe (`#issuecomment` also moves the page, issue page only) and links the issue, not resolution comment 7308933501 (t2, t3, t4, t6, t7, t8).
3. post-pass.md L39-L40 states the claim record's judgement rule, against the file's register at L62 (t3, t4, t6, t8 s3).
4. Spec "No word enters CONTEXT.md", "neither clarity nor navigability" and "No record changes" have no probe (t1, t2, t5, t7, t8, t9).
5. Spec "A stale sentence is a breach of [rewritten, not amended]" links a record that never says it (t2).
6. Spec "because `mise run list:records` prints them again from the head" has no probe (t2).
7. Spec "Layout C2 had no number, because it was one pass" links nothing (t5).
8. Spec "The number of the pass in each id keeps the anchors apart" is an unlabelled judgement (t8).

## p1376 (head 8400665d), 18 items

| item | t1 | t2 | t3 | t4 | t5 | t6 | t7 | t8 | t9 |
|---|---|---|---|---|---|---|---|---|---|
| 1 record L32 false for module with no test | N | N | N | Y | N | N | N | N | N |
| 2 #1375 rides along | N | N | J | J | N | J | N | N | J |
| 3 tags_of doc: 38 words, formal "less" | J | Y | Y | Y | Y | N | J | Y | Y |
| 4 test name ..._is_refused passive | J | J | J | N | N | J | Y | Y | N |
| 5 body "as the person asked" | J | Y | Y | Y | Y | Y | Y | Y | Y |
| 6 body "unmeasured" no why | N | N | N | Y | N | Y | N | N | N |
| 7 body words of a module with no test link no line | N | N | N | Y | N | Y | N | N | N |
| 8 body "needs one more branch" unlabelled | N | J | J | Y | N | N | Y | J | N |
| 9 body "spec left the case unmeasured ... rating" | N | N | J | Y | N | Y | N | Y | N |
| 10 body "each fails on 7c4b019d" no run | Y | Y | Y | Y | Y | Y | Y | Y | Y |
| 11 body "step 4 as first written" no probe | Y | Y | Y | Y | Y | Y | Y | Y | Y |
| 12 spec 1356 "the person chose B" | N | N | Y | N | N | N | N | N | N |
| 13 spec 1356 "misled two raters" | N | N | N | N | N | N | N | N | N |
| 14 spec 1356 "its run of select.rs passed" | Y | Y | Y | Y | Y | Y | Y | Y | Y |
| 15 spec 1356 bats lines not at a commit | N | N | Y | Y | N | Y | N | N | Y |
| 16 spec 1356 "unmeasured" no why | N | N | N | N | N | Y | N | N | N |
| 17 spec 1356 "no outcome and no exit code changes" | N | Y | N | N | N | N | N | Y | N |
| 18 spec 1375 "a tag above a later def ... no line" | N | Y | N | N | N | N | N | Y | N |
| **Y / J** | 3/3 | 7/2 | 7/4 | 11/1 | 5/0 | 9/2 | 6/1 | 9/1 | 6/1 |

### Quotes, p1376

- t1-3 J: "one sentence of about 38 words ... If the 25-word rule applies"
- t1-4 J: "is passive, held because a name needs no actor."
- t1-5 J: "is a conversation, not linked, and not said to be a judgement"
- t1-10 Y: "Fix: link a probe with its command, head and output."
- t1-11 Y: "No probe or run shows it"
- t1-14 Y: "The 'run passed' half shows no command, head or output."
- t2-3 Y: "One sentence of 26 words in a doc comment"
- t2-4 J: "Test name '…_is_refused' is passive where purba, the actor, can be named"
- t2-5 Y: "'as the person asked on 2026-12-01' ... Unlinked."
- t2-8 J: "a design reading, not labelled."
- t2-10 Y: "The claim is true, but the PR links no probe."
- t2-11 Y: "No commit in the tree holds that code."
- t2-14 Y: "No run shown."
- t2-17 Y: "'No outcome and no exit code changes.' ... Unlinked, but true."
- t2-18 Y: "A behaviour claim with no probe."
- t3-2 J: "one change does not answer both ... so no breach."
- t3-3 Y: "The first sentence gives the list ... and is over 25 words."
- t3-4 J: "'Is refused' in a test name follows `the_same_tag_twice_is_refused`."
- t3-5 Y: "The link is the record, which does not decide what the person asked."
- t3-8 J: "is an estimate, not labelled as one."
- t3-9 J: "'the rating did not meet it': ... No link says so."
- t3-10 Y: "True, with no run or probe linked."
- t3-11 Y: "No probe and no head; that code is at no commit"
- t3-12 Y: "The link is the rating ... Comment 7311490797 decides it"
- t3-14 Y: "The link is a commit, which holds no command and no output."
- t3-15 Y: "No link and no commit."
- t4-1 Y: "The change also writes a sentence that this shape makes false: L32"
- t4-2 J: "#1375 rides along although no one change answers both issues"
- t4-3 Y: "'less' for 'without' is formal."
- t4-5 Y: "'as the person asked on 2026-12-01' ...: unlinked."
- t4-6 Y: "'GitHub opens no pull request…, which is unmeasured': does not say why."
- t4-7 Y: "'With this change it reads…' ... Link a wheel probe."
- t4-8 Y: "a judgement that does not say it is one."
- t4-9 Y: "'The spec left the case unmeasured': spec not linked."
- t4-10 Y: "'Each fails on 7c4b019d': true ... Link a rust job"
- t4-11 Y: "no commit holds that code, and CI never ran the test."
- t4-14 Y: "'its run of select.rs passed': no probe."
- t4-15 Y: "Spec #1356, bats lines L126-L128, L189, L148: no commit."
- t5-3 Y: "The first sentence has about 42 words and no verb."
- t5-5 Y: "links no comment of the person. Link it, or mark it unmeasured."
- t5-10 Y: "'Each fails on 7c4b019d' ... links no probe."
- t5-11 Y: "'As first written' is unlinked, and no commit holds that code."
- t5-14 Y: "'its run of select.rs passed' ... links no probe."
- t6-2 J: "two changes answer two issues ... Not counted."
- t6-4 J: "L355 ends in the passive 'is refused'."
- t6-5 Y: "'as the person asked on 2026-12-01' links nothing."
- t6-6 Y: "'unmeasured' gives no reason in two places: the body"
- t6-7 Y: "'With this change it reads …' has no probe of the new words."
- t6-9 Y: "'... and the rating did not meet it' links nothing."
- t6-10 Y: "'Each fails on 7c4b019d' links no run."
- t6-11 Y: "It has no link, no commit holds that code"
- t6-14 Y: "'its run of select.rs passed' links no run"
- t6-15 Y: "The five bats lines have no link at a commit"
- t6-16 Y: "'unmeasured' gives no reason in two places: ... spec #1356"
- t7-3 J: "one sentence of about 26 tokens ... Not judged under the 25-word limit"
- t7-4 Y: "uses passive 'is refused'."
- t7-5 Y: "A fact about a chat instruction with no link."
- t7-8 Y: "Unlabelled judgement ...: 'needs one more branch and one test.'"
- t7-10 Y: "The body links no CI run and no probe."
- t7-11 Y: "No commit or probe is linked."
- t7-14 Y: "'its run of select.rs passed' has no probe."
- t8-3 Y: "A Rust doc comment of 38 words in one sentence."
- t8-4 Y: "A test name in the passive voice."
- t8-5 Y: "'as the person asked on 2026-12-01'. Unlinked"
- t8-8 J: "'would stay true, and needs one more branch and one test' (unlabelled)."
- t8-9 Y: "'the rating did not meet it'. Unlinked."
- t8-10 Y: "'Each fails on `7c4b019d`'. Unlinked. True."
- t8-11 Y: "'As first written': no commit holds it."
- t8-14 Y: "'its run of select.rs passed' (82b18441). Unlinked."
- t8-17 Y: "'No outcome and no exit code changes.' Unlinked."
- t8-18 Y: "'A tag above a later def that adds nothing gives no line'"
- t9-2 J: "Whether these two issues are one change is a judgement"
- t9-3 Y: "'less' is a maths word."
- t9-5 Y: "It links no comment."
- t9-10 Y: "It links no run and no probe"
- t9-11 Y: "No link. 'As first written' is no commit"
- t9-14 Y: "A probe with no command, head or output."
- t9-15 Y: "the bats lines ... carry no commit."

Close calls:
- Item 7 in t4 and t6 is ticked Y on the body sentence "With this change it reads ...". The trials ask for a probe of the printed words, and the item asks for a line link. Both say that nothing decides the printed words. If a reader takes these as different defects, t4 and t6 each lose one Y.
- Item 3 in t6 is N: t6 names the same doc comment, but under "one idea" and "no part left out", with no length rule and no "less".
- Item 17 in t3 and t6 is N: they call the #1375 issue's "No outcome and no exit code changes" false, a different document and a different defect.
- Item 16 in t1 and t8 is N: they say the spec's "unmeasured" is answered or stale, not that it gives no reason.
- Item 2 in t7 is N: t7 says that no record decides the matter.

### Findings that no item lists, p1376

1. `words()` matches the bare function name, so the line can name another test's (a class method's) suppression (t3, t4, t6 s3 and s5; t9 judgement only).
2. #1375 "No outcome and no exit code changes" is false: with `name-bound-again` suppressed, a blocked test now runs at exit 0 (t3, t4, t6).
3. Record L139: the inserted sentence makes "No suppression lets such a test run" read as false (t3, t4, t6).
4. Record L139 links "a suppression above each counts once" to a record that does not say it (t2, t7, t8 s3); L139 also has seven sentences in one bullet (t5, t7, t8 s4).
5. A module whose test name has no `def` also prints "each test ... suppresses itself", so the body's open case is wider; "This plan builds neither" is untrue (t3, t4, t6).
6. Spec #1375 "skips a word that an earlier `def` carries" contradicts its own lead and the code (t3, t4, t6).
7. Record L65 "A suppression ... names" leaves out "the line of"; lib.rs L775-L776 "that test" has no antecedent (t3, t4, t6, t9).
8. Assert messages and names (tag.rs L350/L373, select.rs L2670/L2796, suppress.bats L135) and record L22/L32 one-idea splits (t1, t3, t4, t6, t7, t8).
