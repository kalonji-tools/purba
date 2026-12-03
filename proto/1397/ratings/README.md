# The line that refuses skip_if beside a known failure, rated blind

A round compares only with itself.

The letters of each rater are in [`KEY.txt`](KEY.txt), the prompt in [`RATER_PROMPT.md`](RATER_PROMPT.md), and the ported tests under [`../benchmark/`](../benchmark/).
The ports and the output of the type checkers are those of the 1391 rating, at `83d4cc38`. This round adds [`../rules/KNOWN_FAILURE.md`](../rules/KNOWN_FAILURE.md), and the wheel adds the refusal to `13a83058` and the three commits of `skip_if`.
What each runner prints for each task, before the raters ran: [`probes/tasks.txt`](probes/tasks.txt).

## The two tasks

The mean of the three raters, by runner. Each score is 1 to 5, and 5 is best.
purba prints `<test> project error: skip_if stands beside a known failure on the test; a test takes one switch` on each, and exits 4.

| criterion | pytest | oxitest | purba |
|---|---|---|---|
| 8 beside a skip whose condition holds | 4.33 | 3.67 | 2.33 |
| 9 beside a skip whose condition does not hold | 3.33 | 2.33 | 2.67 |

Per rater, pytest · oxitest · purba: criterion 8 is 4·3·2, 4·3·3, 5·5·2; criterion 9 is 4·2·2, 3·2·4, 3·3·2.

On criterion 8, pytest and oxitest skip the test and drop the mark in silence, exit 0.
On criterion 9, the test runs and passes. pytest prints `XPASS … - loguru #1300` and exits 0. oxitest exits 1, and prints `X` and `1 xpassed` with no name and no reason.

## Whether the line was enough

Each rater said that the line was enough to see the fault: 5 of 6, since rater 3 said it of criterion 8 alone. Rater 2 added that it does not say which switch to remove.
Each rater scored the rule more than the words: the task asked to keep the skip, and purba's rule refuses that. Each fix drops one switch. Dropping the skip of criterion 8 gives `raised: NameError: name 'Template' is not defined` on Python 3.12.

## Criteria 1 to 7, and the overall ranking

| criterion | pytest | oxitest | purba |
|---|---|---|---|
| 1 readability | 4.33 | 3.67 | 3.00 |
| 2 clarity | 3.67 | 5.00 | 4.00 |
| 3 ease of use | 4.33 | 4.00 | 3.00 |
| 4 complexity for the tester | 3.67 | 2.00 | 3.00 |
| 5 complexity of the implementation | 2.33 | 1.67 | 3.00 |
| 6 minimum working test | 5.00 | 4.00 | 4.67 |
| 7 fidelity | reference | 5.00 | 4.00 |

Each rater ranked pytest first, oxitest second and purba last.

## Faults of the kit

- Criteria 8 and 9 ask to keep the skip, which purba's rule refuses, so purba cannot score high on either by construction. The rule came from D6 of [the answer of 1019](https://github.com/kalonji-tools/purba/issues/1019#issuecomment-6917084829), and the round rates its words.
- Each porter's `NOTES.md` counts only the two tests that it ported, and the oxitest notes cite a `run-output.txt` that left the folder, as in the 1391 rating.
