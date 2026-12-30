# A blind rating of the row under a breach of a replay that read the expectations in order

Three raters, each in a fresh context, score each screen on criterion 8, "what the line tells". The issue is [#1921](https://github.com/kalonji-tools/purba/issues/1921).

This branch starts at `ec0c2ae2`, the prototype of [#1915](https://github.com/kalonji-tools/purba/issues/1915), [#1916](https://github.com/kalonji-tools/purba/issues/1916) and [#1918](https://github.com/kalonji-tools/purba/issues/1918). It is never merged. It adds `PURBA_PROTO_ROW` to [`crates/execution/src/proto.rs`](../../crates/execution/src/proto.rs), and a project error of an extra run now replaces the outcome of its case. Before, the prototype gave `[not-repeatable]` there.

## The forms

| form | the row, for a replay that read the expectations in order |
|---|---|
| `runs-again` | `as purba ran the test again, up to <expectation>` |
| `after-the-others` | `as purba read <expectation> after the ones before it` |
| `expectation-only` | `as purba read <expectation>` |
| `no-row` | none |
| `pytest` | pytest 9.2.0, with the fixtures ported |
| `oxitest` | oxitest 4.0.0, with `--serial` and the fixtures ported |

A replay that read one expectation alone keeps the row of `main` in each form of purba: `as purba read <expectation> alone`.

## The tests

| file | what the second run of the test meets |
|---|---|
| `test_desk.py` | in order: the undo of the stock raises |
| `test_till.py` | in order: the build of the stock raises |
| `test_shelf.py` | in order: the undo leaves the stock changed |
| `test_office.py` | alone: the undo of the stock raises, so each form of purba prints the same row |
| `test_mine.py` | a test that the rater writes |

## The files

`blind.sh` builds the folders, and draws the letters until no form of purba comes before another one for all three raters. `KEY.txt` holds the draw. `RATER_PROMPT.md` is the prompt. `screens.sh` prints each screen of purba into `screens/`. `means.sh` reads `ratings/`. Each ran on Linux with CPython 3.12.15.

## The scores

Each score is the mean of three raters on criterion 8, and 5 is best. `means.txt` holds each rater's score. A round compares only with itself.

| form | desk | till | shelf | office | mine |
|---|---|---|---|---|---|
| `runs-again` | 4.00 | 4.33 | 4.00 | 3.00 | 4.00 |
| `after-the-others` | 3.00 | 2.67 | 3.00 | 3.00 | 3.67 |
| `expectation-only` | 3.00 | 2.67 | 2.67 | 3.00 | 3.33 |
| `no-row` | 2.33 | 2.00 | 2.00 | 3.00 | 3.33 |
| `pytest` | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| `oxitest` | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |

## What the raters said

- **`runs-again`:** "again" names the cause in one word (raters 1 and 3), and it is the only lead on `test_shelf.py` (3 of 3). "up to" can leave out the expectation that it names, and the run reads it (raters 1 and 3).
- **`after-the-others`:** it says how much the run read, and not that it is a second run (3 of 3). It fits badly where the stock never opened (3 of 3).
- **`expectation-only`:** it leaves open whether the run read the expectation alone (3 of 3).
- **`no-row`:** nothing says which run failed, so raters 1 and 2 would have deleted the lock file of `test_till.py`, and rater 3 blamed a stale lock.
- **The row of `main` for a reading alone, on `test_office.py`:** it scored 3.00 in each form of purba. It does not say that this is a second run (3 of 3).

## Limits

- The screens and the files name the runners, and each rater's context held notes on purba.
- The test of raters 1 and 2 gives `[not-repeatable]`, and not the row, so only rater 3's scores of `mine` tell the forms apart.
- The agent that wrote the seeds had guessed that `runs-again` would win.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
- pytest and oxitest run each test once, so they have nothing to say about a second run.
- Nothing ran on macOS, and no test comes from a real suite.
