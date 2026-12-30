# A blind rating of the row under a breach of a replay that read one expectation alone

Three raters, each in a fresh context, score each screen on criterion 8, "what the line tells". The issue is [#2004](https://github.com/kalonji-tools/purba/issues/2004).

This branch starts at `9f587670`, the last commit of [the rating of the other row](../1921/README.md). It is never merged. It adds `PURBA_PROTO_ALONE` to [`crates/execution/src/proto.rs`](../../crates/execution/src/proto.rs).

## The forms

| form | the row, for a replay that read one expectation alone |
|---|---|
| `alone` | `as purba read <expectation> alone`, the row of `main` |
| `again-and-read` | `as purba ran the test again, and read <expectation> alone` |
| `again-for` | `as purba ran the test again, for <expectation> alone` |
| `pytest` | pytest 9.2.0, with the fixtures ported |
| `oxitest` | oxitest 4.0.0, with `--serial` and the fixtures ported |

A replay that read the expectations in order has one row in each form of purba, which [#1921](https://github.com/kalonji-tools/purba/issues/1921#issuecomment-8223873665) picked: `as purba ran the test again, up to <expectation>`.

## The tests

| file | what the second run of the test meets |
|---|---|
| `test_desk.py` | in order: the undo of the stock raises, so each form of purba prints the same row |
| `test_till.py` | alone: the build of the stock raises |
| `test_shelf.py` | alone: the undo leaves the stock changed |
| `test_office.py` | alone: the undo of the stock raises |
| `test_mine.py` | a test that the rater writes |

`test_till.py` and `test_shelf.py` are those of `../1921`. Their code under test now starts a thread, so purba reads each later expectation by a replay.

## The files

`blind.sh` builds the folders, and draws the letters until no form of purba comes before another one for all three raters. `KEY.txt` holds the draw. `RATER_PROMPT.md` is the prompt. `screens.sh` prints each screen of purba into `screens/`. `means.sh` reads `ratings/`. Each ran on Linux with CPython 3.12.15.

## The scores

Each score is the mean of three raters on criterion 8, and 5 is best. `means.txt` holds each rater's score. A round compares only with itself.

| form | till | shelf | office | mine | desk |
|---|---|---|---|---|---|
| `again-for` | 4.00 | 3.33 | 4.00 | 4.00 | 4.00 |
| `again-and-read` | 3.67 | 3.33 | 4.00 | 3.67 | 4.00 |
| `alone` | 2.67 | 2.33 | 3.00 | 2.67 | 4.00 |
| `pytest` | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| `oxitest` | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |

## What the raters said

- **`again-for`:** it is true on each file, also where the build of the stock raises (3 of 3). It leaves open how much the run read (3 of 3).
- **`again-and-read`:** it says how much the run read. Where the build of the stock raises, it is false, because the run read nothing (3 of 3).
- **`alone`:** it does not say that this is a second run (3 of 3). Where the build of the stock raises, it is false too (3 of 3).

## Limits

- The screens and the files name the runners, and each rater's context held notes on purba.
- The agent that wrote the seeds had written `again-and-read` down as the candidate, and added `again-for` before the raters ran.
- Raters 1 and 2 say that they read the three screens of purba side by side, or two before the third.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
- pytest and oxitest run each test once, so they have nothing to say about a second run.
- Nothing ran on macOS, and no test comes from a real suite.
