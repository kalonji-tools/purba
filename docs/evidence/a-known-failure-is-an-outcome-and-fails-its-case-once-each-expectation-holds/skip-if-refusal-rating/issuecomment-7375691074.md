## Resolved

**The person let `skip_if` and a known failure fit on one test, on 2026-12-03, after the rating. The words of the line are moot.**

The mean of three blind raters, by runner. Each score is 1 to 5, and 5 is best.

| criterion | pytest | oxitest | purba |
|---|---|---|---|
| 8 a known failure beside a skip whose condition holds | 4.33 | 3.67 | 2.33 |
| 9 a known failure beside a skip whose condition does not hold | 3.33 | 2.33 | 2.67 |

- purba printed `<test> project error: skip_if stands beside a known failure on the test; a test takes one switch`, exit 4, on each.
- Five of six answers said that the line was enough to see the fault. Rater 2 added that it does not say which switch to remove.
- Each rater scored the rule more than the words. The task kept the skip, and purba refused it.
- On criterion 8, pytest and oxitest skip the test and drop the mark in silence. On criterion 9, pytest prints `XPASS` and exits 0. oxitest exits 1 and names no test.

The person then asked whether the two are distinct. They act at different stages: `skip_if` decides whether a case runs, and a known failure reads the outcome of a case that ran. D6 of [How does a tester switch a test off with its reason, and what does the run show for it?](https://github.com/kalonji-tools/purba/issues/1019#issuecomment-6917084829) gave no reason for the refusal.

| asset | where |
|---|---|
| the scores, the prompt and the faults of the kit | [`proto/1397/ratings/README.md` at `2dc30808`](https://github.com/kalonji-tools/purba/blob/2dc30808/proto/1397/ratings/README.md) |
| what each runner prints, before the raters ran | [`proto/1397/ratings/probes/tasks.txt` at `2dc30808`](https://github.com/kalonji-tools/purba/blob/2dc30808/proto/1397/ratings/probes/tasks.txt) |
| the wheel | `9401958e`: `13a83058`, the three commits of `skip_if`, and the refusal |

[A test carries skip_if beside a known failure, and the skip wins when its condition holds](https://github.com/kalonji-tools/purba/issues/1398) records the fit. [Refuse a test that carries skip_if and a # purba: known_failure[…] comment](https://github.com/kalonji-tools/purba/issues/1396) closes as not planned.

Assisted-by: Claude:claude-opus-5-5
