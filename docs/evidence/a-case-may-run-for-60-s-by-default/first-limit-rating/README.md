# A blind rating of the screen of a test that ran past its time limit, and of the name of the setting

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells", and each name on criterion 9, "what the key tells". The issue is [#1900](https://github.com/kalonji-tools/purba/issues/1900).

## The forms

Each screen is a real run on Linux with CPython 3.14.4, a limit of 2 s, and a kill 1 s later.

| form | what it is |
|---|---|
| `says-killed` | the line of a killed test ends with `, and purba killed it` |
| `outcome-only` | the same line without those words (`PURBA_PROTO_KILLED=quiet`) |
| `pytest` | pytest 9.2.0 with pytest-timeout 2.4.0 |
| `oxitest` | oxitest 4.0.0, with `--serial` |

Both forms of purba are the wheel of `9b62d914`. Its crates are those of `proto/1897-time-limit` at `b623e9de`, plus the switch for the words, and the end of a module as a project error.

## The tests

| file | what hangs |
|---|---|
| `test_stock.py` | a test that waits for a row, and stops when purba asks |
| `test_report.py` | a retry loop under a bare `except:`, so purba kills it with a changed stock |
| `test_server.py` | the load of the module |
| `test_audit.py` | an `atexit` function of the module |
| `test_mine.py` | two hangs that the rater wrote, in `own-seeds/` |

`seeds/` runs unchanged under both forms of purba. `ported/` holds the stock, the two tests that take it and the limit, as pytest and oxitest spell them. `names/` holds the setting as each runner writes it.

## How

- `blind.sh` builds the folder of each rater, and draws the order of the forms and the names. `KEY.txt` holds the draw.
- `screen.py` runs a command in a terminal of its own, and a terminal emulator (pyte 0.8.2) gives the screen at the end. It kills a runner after 8 s.
- Each rater got `RATER_PROMPT.md` with its own number.
- `screens/` holds the screen of each form for each file, from rater 1's folder.
- `ratings/` holds each report word for word, and `means.sh` turns the letters into forms, and prints `means.txt`.

## Limits

- The screens print the names of the runners, and the test files import them. Each rater said so.
- No runner reads the two names of purba yet, so the raters judged them on paper.
- The agent wrote the seeds. No real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
