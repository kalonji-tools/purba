**Read:** the two commits, the diff, the pull request body, the issue body, [the spec](https://github.com/kalonji-tools/purba/issues/1351#issuecomment-7305705150), [the run of the mutant](https://github.com/kalonji-tools/purba/pull/1353#issuecomment-7305997486), [the test critique](https://github.com/kalonji-tools/purba/pull/1353#issuecomment-7306049910), and `gh pr checks 1353`. I ran no probe of purba, and I built no wheel.

`mise run list:records -- --added 'docs/decisions/*.md'` prints no line. The change adds no line to a record, so nothing is judged.

**Unmeasured:** that the third case passes on CI. At this pass the `wheel` arms of [run 46612701918](https://github.com/kalonji-tools/purba/actions/runs/46612701918) on `79a5482e` were in progress. The two first cases passed on every arm of [run 46611266212](https://github.com/kalonji-tools/purba/actions/runs/46611266212) on `11773793`.

I did not judge the issue body or the two other comments. [The claim record, L88](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L88) leaves the issue body and the critique to the reviewer. [L38](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L38) does not name the comment of the mutant's run.
