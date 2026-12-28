# A blind rating of the fixes for the line of a test that gives another reading on each run

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells". None of them rated in [the first rating](../1916/README.md). The issue is [#1918](https://github.com/kalonji-tools/purba/issues/1918).

## The forms

Each screen is a real run on Linux with CPython 3.12.15.

| form | the line after `[not-repeatable] <assert>` |
|---|---|
| `as-rated` | `holds in one run of this test, and not in another: look for a draw, a clock or a race`, or `and raises in another` with the same end |
| `short-fix` | `holds, and reads 2 when purba runs the test again: look for a random value, a clock or a race`, or `holds, and raises FileExistsError when purba runs the test again` |
| `full-fix` | the same, and the hint ends with `a clock, a race or what the first run left behind`. Where the other run raises, two rows give the message of the exception and the place |
| `pytest` | pytest 9.2.0 |
| `oxitest` | oxitest 4.0.0, with `--serial` |

The three forms of purba are the wheel of `0e6f3f70`, with `PURBA_PROTO_TELL=again` at `k` = 3 and `PURBA_PROTO_SWAP=1`. `PURBA_PROTO_WORDS` picks the form: `rated`, `short` or `full`.

## The tests

| file | the cause |
|---|---|
| `test_counter.py` | two threads raise a counter, and the code under test has a race |
| `test_parcel.py` | the act draws a `uuid4` |
| `test_till.py` | the act makes a file that it can make only once, so its second run raises |
| `test_guests.py` | the act counts its runs in a file, so its second run reads another value |
| `test_tickets.py` | an expectation changes what the next one reads, so purba prints `[readings-differ]`, the same in each form |
| `test_mine.py` | a test that the rater wrote, in `own-seeds/` |

## How

As the first rating, with five folders for each rater. `blind.sh` draws until no two raters share an order, and no form of purba comes before another one for all three. `KEY.txt` holds the draw, `means.sh` prints `means.txt`, `ratings/` holds each report word for word, and `screens/` holds a screen of each kind from rater 1's folder.

## Limits

- The screens and the files name the runners. Rater 2 says that its context held notes on purba.
- Raters 2 and 3 wrote a test on the order of a `set` of strings. That order is fixed for the life of a process, so no form of purba printed a line for it, and the scores of `mine` say little about the line.
- The seeds and the fixes were written by the agent, who knew what the first raters asked for. `test_guests.py` is there because the hint of `short-fix` misses its cause.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
