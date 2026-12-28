# A blind rating of the screen of a run that hides what a passing test wrote, and of the name of its dial

Three raters, each in a fresh context, scored five screens on criterion 8, "what the line tells", and then four names on criterion 9, "what the key tells". The issue is [#1881](https://github.com/kalonji-tools/purba/issues/1881).

## The forms

Each screen is a real run on CPython 3.12.15.

| form | what it is |
|---|---|
| `main` | purba shows the text of each case, before its line |
| `bare` | purba shows the text of a case that counts against the run, before its line |
| `indented` | the same text, under the line, after four spaces |
| `pytest` | pytest 9.2.0 |
| `oxitest` | oxitest 4.0.0 |

The three forms of purba are the wheel of `proto/1878-held-output` at `cbab7361`, with `PURBA_PROTO_OUTPUT` set to the form and `PURBA_PROTO_CPYTHON=1`.

## The tests

`seeds/` runs unchanged under each form.

| file | what it holds |
|---|---|
| `test_cart.py` | three tests that print; one reads a wrong total |
| `test_reader.py` | a print without a newline and a line of `logging`; one test raises `KeyError` |
| `test_sync.py` | 28 lines of text and then a failure, a second failure, and a pass that prints |
| `test_handle.py` | two passes; CPython ignores an exception of a `__del__` in one |
| `own-seeds/` | the failure that each rater wrote; the cause is only in the text |

`screens/` holds the screen of each form for each file of `seeds/`.

## How

- `blind.sh` builds the folder of each rater, and draws the order of the forms, as V to Z, and of the names. `KEY.txt` holds the draw.
- Each rater got `RATER_PROMPT.md` with its own number.
- `ratings/` holds each report word for word, and each rater's scores and guesses.
- `means.sh` turns the letters into forms, and prints `means.txt`.

## Limits

- The screens give pytest away, and the forms of purba print `purba` in their last line.
- Each runner sends its output through a pipe. There, `main` prints stderr before stdout, and all three raters count that against it. In a terminal, `main` prints both in the order in which the test wrote. Each rater says that it saw the same order in a terminal, but the runner's pipe was still there.
- The draw gave raters 1 and 3 the same letter for `indented`, for `pytest` and for `main`.
- The agent wrote the seeds. No real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
