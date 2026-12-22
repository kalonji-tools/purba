> ⚠️ **Breaches C8 to C10 of [post pass 2](https://github.com/kalonji-tools/purba/pull/1565#issuecomment-7751096940), 2026-12-15.** Three claims below link nothing that decides them: the line that the version "both" prints, that no seed holds a case whose name and `case(` sit on different lines, and that neither rater cites the hint of the sheet. Each holds, and the pass shows the probe of each.

## Replaced: two sentences of the Resolved comment

This replaces two sentences of [the Resolved comment](https://github.com/kalonji-tools/purba/issues/1554#issuecomment-7746954313). The rest of that comment stands.

**The line of a case.** The Resolved comment says that each line "names the line of the name that binds the case, after the name of the case". That was wrong. The rated version "both" prints the line where the `case(…)` starts, since it reads the line of the frame that calls `case` ([`cases.py` L75-L76 at `bb38b4ed`](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/forms/both/cases.py#L75-L76)). The two lines differ only where the name and `case(` sit on different lines, and no seed of the rating holds such a case. The person picked the line where the `case(…)` starts, on 2026-12-15, in the session and not on GitHub, so that pick is unmeasured. The first sentence of the answer now reads:

**A line of a case that leaves out an input, unpacks its inputs, gives a key that its test does not take, or is a case of a test of another module names the line where the `case(…)` starts, after the name of the case.**

**The rules sheet.** The Resolved comment says "Raters 1 and 2 did not cite the sheet". That was false. Rater 1 cites the rules sheet at [L123 and L130 of its scores](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/rater1_scores.md?plain=1#L123-L130), and rater 2 at [L104](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/rater2_scores.md?plain=1#L104). Neither cites the hint that the sheet promises. [Post pass 1 of #1565](https://github.com/kalonji-tools/purba/pull/1565#issuecomment-7748343895) found it, as breach C5. The sentence now reads:

**Raters 1 and 2 did not cite the hint of the sheet, and they too scored the versions with a hint higher on seeds 3 and 4.**

Assisted-by: Claude:claude-opus-5-5

