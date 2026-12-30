# A prototype of the fingerprints around a reading, and a blind rating of its two lines

The issue is [#1790](https://github.com/kalonji-tools/purba/issues/1790). This branch starts at `460cee34`, and is never merged.

## The prototype

[`crates/execution/src/worker/around.rs`](../../crates/execution/src/worker/around.rs) takes the fingerprint of each `Samples` and each `Checkpoints` stock of a case before and after each reading, in the process that reads.

| variable | what it picks |
|---|---|
| `PURBA_PROTO_CHANGED` | the words of the line about a reading that changed a stock |
| `PURBA_PROTO_RAISED` | the words of the line about a fingerprint that raised |

Each one takes `names-the-reading`, `names-the-moment` or `states-the-rule`.

## The rating

Three raters, each in a fresh context, score each line on criterion 8, "what the line tells". The files that a tester writes are the same for each form, so no other criterion applies.

| form | the line about a reading that changed a stock |
|---|---|
| `names-the-reading` | `[stock-changed-in-reading] <expectation> changed the stock <stock> as purba read it; make that change in the act`, and a row for each of the two values |
| `names-the-moment` | `[stock-changed-in-reading] the stock <stock> changed while purba read <expectation>; change it in the act, and assert the result`, and the same rows |
| `states-the-rule` | `[stock-changed-in-reading] reading <expectation> changed the stock <stock>: a check reads what the act made, and changes nothing` |

| form | the line about a fingerprint that raised |
|---|---|
| `names-the-reading` | `<stock>.fingerprint raised <error>`, and a row `after purba read <expectation>` |
| `names-the-moment` | `after purba read <expectation>, <stock>.fingerprint raised <error>` |
| `states-the-rule` | `<stock>.fingerprint raised <error> after purba read <expectation>` |

Each form of this line ends in a row `raised in fingerprint() at <file>:<line>`.

pytest 9.2.0 and oxitest 4.0.0, with `--serial`, stand beside them. Each rater gets the two lines in other pairs.

| file | what happens in it |
|---|---|
| `test_orders.py` | the one expectation takes a row out of a database |
| `test_site.py` | the second expectation counts a view in a file |
| `test_feed.py` | another process writes to the file while purba reads, so the expectation itself changes nothing |
| `test_ledger.py` | the expectation moves the file that the fingerprint reads |
| `test_till.py` | the act leaves a state that the fingerprint cannot read |
| `test_mine.py` | two tests that the rater writes |

## The files

`blind.sh` builds the folders and draws the letters, which `KEY.txt` holds. `RATER_PROMPT.md` is the prompt. `ported/make.sh` writes the ports to pytest and to oxitest from `seeds/`. `screens.sh` prints each screen of purba into `screens/`. `means.sh` reads `ratings/`. Each ran on Linux with CPython 3.14.4.

## The scores

`means.sh` prints these means, and `means.txt` holds the score of each rater. `ratings/` holds each report, and `own/` the notes and the tests that each rater wrote. A round compares only with itself.

| a reading that changed a stock | orders | site | feed | mine | all |
|---|---|---|---|---|---|
| `names-the-moment` | 4.67 | 4.00 | 3.00 | 4.00 | 3.92 |
| `names-the-reading` | 4.33 | 4.33 | 2.00 | 4.33 | 3.75 |
| `states-the-rule` | 3.00 | 2.33 | 1.33 | 2.33 | 2.25 |
| pytest, oxitest | 1.00 | 1.00 | 1.33 | 1.00 | 1.08 |

| a fingerprint that raised | ledger | till | mine | all |
|---|---|---|---|---|
| `names-the-reading` | 4.00 | 4.00 | 3.33 | 3.78 |
| `names-the-moment` | 4.00 | 3.00 | 3.00 | 3.33 |
| `states-the-rule` | 3.00 | 3.67 | 2.33 | 3.00 |
| pytest, oxitest | 1.00 | 1.33 | 1.33 | 1.22 |

The raters are one model. The screens name purba, pytest and oxitest, and each rater said that its context held notes about purba, so the letters hid little.

## The probes

`scenarios/run.sh <venv>` runs purba on each module of `scenarios/`, and `main.txt` and `prototype.txt` hold what the two wheels print. `cost/cost.sh <venv of main> <venv of the prototype>` wrote `cost/result.txt`. `suite.txt` holds the tests of `main` that fail on the prototype.
