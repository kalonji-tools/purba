# A blind rating of the line that names the case at the prompt of the debugger, and of the lines that a second Ctrl-C prints

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells". The issue is [#1895](https://github.com/kalonji-tools/purba/issues/1895).

## The forms

Each screen is a real run on Linux with CPython 3.13.13.

| form | what it is |
|---|---|
| `stops` | the line above the prompt is `<case> stops` |
| `in-the-debugger` | the line is `<case> in the debugger` |
| `has-the-terminal` | the line is `<case> has the terminal` |
| `no-line` | no such line, for comparison |
| `lines-1`, `lines-4` | a second Ctrl-C prints the line of each case that started, with one case at once and with four |
| `text-alone` | a second Ctrl-C prints only what the running case wrote, with one case at once |
| `pytest` | pytest 9.2.0 |
| `oxitest` | oxitest 4.0.0, with `--serial` |

The forms at the prompt run up to four cases at once. They and `lines-*` are the wheel of `proto/1808-prompt-turns` at `9afe1174`. `text-alone` is the wheel of `proto/1878-held-output` at `cbab7361`, with `PURBA_PROTO_OUTPUT=indented`.

## The tests

| file | what it holds |
|---|---|
| `test_price.py` | one test with two cases, and each stops |
| `test_order.py` | two tests stop, one fails and one passes |
| `test_stock.py` | one test stops while a slow one runs and one fails; each writes |
| `test_sync.py` | one test hangs, and its `finally` hangs too |

`seeds/` runs unchanged under each form of purba. `ported/` spells the cases of `test_price.py` for pytest and for oxitest.

## How

- `blind.sh` builds the folder of each rater, and draws the order of the forms. `KEY.txt` holds the draw.
- `type.py` types the keys in a terminal of its own, and a terminal emulator (pyte 0.8.2) gives the screen at the end.
- Each rater got `RATER_PROMPT.md` with its own number.
- `screens/` holds the screen of each form for each file, from rater 1's folder.
- `ratings/` holds each report word for word, and `means.sh` turns the letters into forms, and prints `means.txt`.

## Limits

- The screens print the names of the runners, and `test_price.py` imports pytest or oxitest where they run it.
- Raters 2 and 3 say that their context held notes of the purba project. The index of those notes names no form of this rating.
- purba ran up to four cases at once at the prompt, and pytest and oxitest ran one.
- Each rater read the screen as it stood at the end of the run, and saw no live terminal.
- The agent wrote the seeds. No real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
