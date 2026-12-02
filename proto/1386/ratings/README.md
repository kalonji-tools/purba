# The three lines that refuse a skip_if, rated blind

A round compares only with itself.

The letters of each rater are in [`KEY.txt`](KEY.txt), the prompt in [`RATER_PROMPT.md`](RATER_PROMPT.md), and the ported tests under [`../benchmark/`](../benchmark/).

## The three mistakes

The mean of the three raters, by runner. Each score is 1 to 5, and 5 is best.

| criterion | the line purba prints | pytest | oxitest | purba |
|---|---|---|---|---|
| 8 a reason from a name | `the reason of skip_if is no string literal with text, such as "needs a POSIX pipe"` | 5.00 | 4.67 | 2.00 |
| 9 the skip twice | `skip_if stands twice on the test; join the conditions with or, under one reason` | 5.00 | 4.67 | 2.67 |
| 10 a condition that is no bool | `TypeError: the condition of skip_if is a NoneType, not a bool` | 2.00 | 4.00 | 4.33 |

Per rater, pytest · oxitest · purba: criterion 8 is 5·5·2, 5·5·2, 5·4·2; criterion 9 is 5·5·2, 5·5·3, 5·4·3; criterion 10 is 2·5·4, 2·4·5, 2·3·4.

pytest and oxitest print no line for criteria 8 and 9: each accepts the form, and the test runs. On criterion 10, pytest runs a string condition as code, and prints `NameError: name 'true' is not defined` with `CI=true`. oxitest reads the value as true or false, and prints nothing.

## Whether the line was enough

Each rater fixed each of purba's three lines from the line alone, and said that the line was enough: 9 of 9.
Each rater scored criteria 8 and 9 low for the refusal, not for the words: the fix of criterion 8 puts the literal back, and leaves `REASON` unused, and the fix of criterion 9 merges the two reasons into one.

## What the raters found in the lines

- The fix of the skip twice merges the two reasons into one, which no longer says which condition fired (each rater).
- No line of a `skip_if` names its line number (rater 3).
- A condition that is no `bool` blocks each test of its file (raters 1 and 2).

## Criteria 1 to 7, and the overall ranking

| criterion | pytest | oxitest | purba |
|---|---|---|---|
| 1 readability | 4.00 | 3.33 | 3.33 |
| 2 clarity | 3.67 | 4.33 | 4.00 |
| 3 ease of use | 4.33 | 3.67 | 3.00 |
| 4 complexity for the tester | 3.00 | 2.00 | 3.67 |
| 5 complexity of the implementation | 2.00 | 2.00 | 3.67 |
| 6 minimum working test | 5.00 | 4.00 | 4.33 |
| 7 fidelity | reference | 5.00 | 4.00 |

Each rater ranked oxitest above purba. Rater 3 scored them level, 3.51 · 3.51, and broke the tie on fidelity.

## Faults of the kit

- Each porter's `NOTES.md` counts only the two tests that it ported, so each reads as stale beside an `OUTPUT.txt` of 22 cases. Each rater noted it.
- The oxitest porter's notes cite a `run-output.txt` that left its folder: it is [`porter_oxitest_run.txt`](porter_oxitest_run.txt).
- purba's port of `test_add_option_format.py` is the one of the 1383 rating. It resets the logger before each test, not after.
