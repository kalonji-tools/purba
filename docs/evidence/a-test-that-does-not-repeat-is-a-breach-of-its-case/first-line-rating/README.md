# A blind rating of the line of a test that gives another reading on each run, and of the name of its check

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells", and each name on criterion 9, "what the name tells". The issue is [#1916](https://github.com/kalonji-tools/purba/issues/1916).

## The forms

Each screen is a real run on Linux with CPython 3.12.15.

| form | what it is |
|---|---|
| `what-it-saw` | `[runs-differ] <assert> holds in one run of this test, and not in another`, or `and raises in another` |
| `and-where-to-look` | the same, and `: look for a draw, a clock or a race` after it (`PURBA_PROTO_LOOK=1`) |
| `pytest` | pytest 9.2.0 |
| `oxitest` | oxitest 4.0.0, with `--serial` |

Both forms of purba are the wheel of `026f2b6d`, with `PURBA_PROTO_TELL=again` at `k` = 3. Its crates are those of `proto/1915-run-again` at `e3f9f1b9`, plus the two forms and the new name.

The names are `runs-differ`, `not-repeatable` and `flaky`, each in a line with its words cut off, and in a suppression.

## The tests

| file | the cause |
|---|---|
| `test_counter.py` | two threads raise a counter, and the code under test has a race |
| `test_parcel.py` | the act draws a `uuid4` |
| `test_till.py` | the act makes a file that it can make only once, so its second run raises |
| `test_tickets.py` | an expectation changes what the next one reads, so purba prints `[readings-differ]` |
| `test_mine.py` | a test that the rater wrote, in `own-seeds/` |

`seeds/` runs unchanged under each runner. `ported/` holds the settings of pytest and oxitest. The code under test keeps a thread alive that writes a log, because purba runs a test again only when it cannot fork the case.

## How

- `blind.sh` builds the folder of each rater, and draws the order of the forms and the names. `KEY.txt` holds the draw. No two raters got the same order, and `and-where-to-look` came before `what-it-saw` for two of the three.
- `screen.py` runs a command in a terminal of its own, and a terminal emulator (pyte 0.8.2) gives the screen at the end. Each run gets an empty temporary folder.
- Each rater got `RATER_PROMPT.md` with its own number. It scored the names first, before it saw a screen, and read the screens before the code under test.
- `ratings/` holds each report word for word, and `means.sh` turns the letters into forms, and prints `means.txt`.
- `screens/` holds a screen of each kind, from rater 1's folder, run again until it showed.
- `own-seeds/` holds each rater's own test, its guesses of the names, and what it read from the screens alone.

## The order of the extra runs

Two raters saw `[readings-differ]` where the clock was the cause. `order/order.sh` counts that on their two tests. `turn` is the order of the prototype: in order, then alone, three times. `swap` reverses the second pair (`PURBA_PROTO_SWAP=1`, added after the rating). `order/order.txt` holds the counts.

## Limits

- The screens and the files name the runners.
- The raters could not suppress the check, because the prototype does not build that. The names in a suppression were judged on paper.
- Raters 1 and 3 wrote a test whose cause is a clock, which the hint names. Rater 2's test takes the first of a `set` of names, whose order is fixed for the life of a process, so no run of purba printed a line for it.
- The seeds were written by the agent, who knew the hint. A draw and a race are two of its three words.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
