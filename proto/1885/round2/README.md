# The second blind rating, of the mended words

The [first rating](../README.md) found `names-the-raiser` false where C code raises. `names-raiser-or-step` mends that, and says `of the test` after the line number. Three raters in fresh contexts scored it beside two forms of the first rating, pytest 9.2.0 and oxitest 4.0.0.

| form | the line for a `__del__` that raises | the line for a file on a full disk |
|---|---|---|
| `names-raiser-or-step` | `Connection.__del__ raised <error> (shop/post.py:18) at line 5 of the test, and Python ignored it` | `<error> came at line 5 of the test, while finalizing file <…>, and Python ignored it` |
| `names-the-raiser` | `Connection.__del__ raised <error> (shop/post.py:18) at line 5, and Python ignored it` | `test_writes_the_report raised <error> (test_report.py:5) at line 5, and Python ignored it` |
| `names-the-line` | `line 5 gave <error> (shop/post.py:18), and Python ignored it in Connection.__del__` | `line 5 gave <error> (test_report.py:5), and Python ignored it in test_writes_the_report` |

The files are those of the first rating, and `test_report.py`, whose act leaves a file open on `/dev/full`. The criteria are the same, and criterion 9 comes first. The wheel holds the code at `090096bd`.

## The scores

`means.sh` prints these means, and `means.txt` holds the score of each rater. A round compares only with itself.

| criterion 9 | post | reader | album | journal | report | mine | all |
|---|---|---|---|---|---|---|---|
| `names-raiser-or-step` | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 |
| `names-the-raiser` | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 |
| `names-the-line` | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 |
| pytest | 3.00 | 3.00 | 3.00 | 2.00 | 3.00 | 3.00 | 2.83 |
| oxitest | 2.00 | 2.00 | 2.00 | 2.00 | 2.67 | 2.00 | 2.11 |

| criterion 8 | post | reader | album | journal | report | mine | all |
|---|---|---|---|---|---|---|---|
| `names-raiser-or-step` | 5.00 | 4.00 | 4.00 | 4.00 | 4.00 | 5.00 | 4.33 |
| `names-the-raiser` | 4.00 | 3.00 | 3.33 | 4.00 | 2.00 | 4.00 | 3.39 |
| `names-the-line` | 3.67 | 2.67 | 3.00 | 3.00 | 3.00 | 3.67 | 3.17 |
| pytest | 3.00 | 3.67 | 3.00 | 2.00 | 2.67 | 3.33 | 2.94 |
| oxitest | 2.67 | 2.33 | 2.33 | 2.00 | 2.67 | 2.67 | 2.44 |

## The limits

- The screens name purba, pytest and oxitest, so only the three forms of purba are blind to each other.
- Raters 1 and 2 say that their context held notes on purba, and that they did not use them.
- No rater saw the words for a fixture, a thread, the undo of a stock or a load. `../scenarios/prototype.txt` holds the line of a fixture, a thread and a load.

`RATER_PROMPT.md` is the prompt, and `KEY.txt` holds the letters. `ratings/` holds each report, and `own/` the notes and the tests that each rater wrote. Each run was on Linux with CPython 3.14.4.
