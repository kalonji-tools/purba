# The two lines that refuse the reason of a skip_if, rated blind

A round compares only with itself.

The letters of each rater are in [`KEY.txt`](KEY.txt), the prompt in [`RATER_PROMPT.md`](RATER_PROMPT.md), and the ported tests under [`../benchmark/`](../benchmark/).
The ports and the output of the type checkers are those of the 1386 rating, at `606e04cc`: the rules that this round changes touch no line that a port uses.
What each runner prints for each mistake, before the raters ran: [`probes/tasks.txt`](probes/tasks.txt).

## The two mistakes

The mean of the three raters, by runner. Each score is 1 to 5, and 5 is best.

| criterion | the line purba prints | pytest | oxitest | purba |
|---|---|---|---|---|
| 8 a reason that is no str | `TypeError: the reason of skip_if is a NoneType, not a str` | 4.00 | 1.00 | 5.00 |
| 9 an empty reason | `ValueError: the reason of skip_if is empty` | 1.33 | 3.67 | 5.00 |

Per rater, pytest · oxitest · purba: criterion 8 is 4·1·5, 4·1·5, 4·1·5; criterion 9 is 1·4·5, 1·4·5, 2·3·5.

On criterion 8, the condition is false on Linux. pytest fails the setup of the test with `Error evaluating 'skipif': you need to specify reason=STRING when using booleans as conditions.`, and each rater called the line misleading, since a reason was passed. oxitest prints nothing, and the test runs and passes.
On criterion 9, the condition is true. pytest skips the test with the reason `Skipped`, and names no fault. oxitest stops the whole run with `missing-mark-reason`, exit 3, and runs no test.

## Whether the line was enough

Each rater fixed each of purba's two lines from the line alone, and said that the line was enough: 6 of 6.
Each liked that the line blocks only its own file, and the other 21 cases run.

## What the raters found in the lines

- The line names the file, not the line of the `skip_if` (rater 3).

## Criteria 1 to 7, and the overall ranking

| criterion | pytest | oxitest | purba |
|---|---|---|---|
| 1 readability | 4.33 | 3.67 | 3.00 |
| 2 clarity | 3.67 | 4.67 | 4.00 |
| 3 ease of use | 4.67 | 4.00 | 2.67 |
| 4 complexity for the tester | 3.00 | 2.00 | 4.00 |
| 5 complexity of the implementation | 2.00 | 1.67 | 3.00 |
| 6 minimum working test | 5.00 | 4.00 | 5.00 |
| 7 fidelity | reference | 5.00 | 4.00 |

Each rater ranked purba first. Raters 1 and 2 said that criteria 8 and 9 decide it: without them, each ranks purba last. Rater 3 said that without them oxitest passes pytest.

## Faults of the kit

- Each porter's `NOTES.md` counts only the two tests that it ported, so each reads as stale beside an `OUTPUT.txt` of 22 cases. Each rater noted it, as in the 1386 rating.
- The oxitest porter's notes cite a `run-output.txt` that left its folder: it is [`porter_oxitest_run.txt`](porter_oxitest_run.txt).
- purba's port of `test_add_option_format.py` resets the logger before each test, not after.
