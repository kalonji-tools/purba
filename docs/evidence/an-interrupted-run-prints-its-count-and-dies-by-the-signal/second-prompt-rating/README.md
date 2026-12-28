# A second blind rating of the prompt of the debugger, and of a second Ctrl-C

Three new raters, each in a fresh context, scored a fix for each gap that [the first rating](../1895/README.md) found. The criterion is 8, "what the line tells". The issue is [#1896](https://github.com/kalonji-tools/purba/issues/1896).

## The forms

Each screen is a real run on Linux with CPython 3.13.13.

| form | what it is |
|---|---|
| `each-stop` | `<case> in the debugger` prints above the prompt of each `breakpoint()` |
| `first-stop` | it prints above the first prompt of a case only |
| `count-1`, `count-4` | the count prints after a second Ctrl-C, with one case at once and with four |
| `no-count-1`, `no-count-4` | no count prints |
| `pytest` | pytest 9.2.0 |
| `oxitest` | oxitest 4.0.0, with `--serial` |

`each-stop` and `count-*` are the wheel of `proto/1808-prompt-turns` at `f547501e`, and `first-stop` and `no-count-*` that of `9afe1174`. `each-stop` and `first-stop` run up to four cases at once.

## The tests

`seeds/` runs unchanged under each form.

| file | what it holds |
|---|---|
| `test_basket.py` | one test stops twice in the code under test, and another stops there once |
| `test_rows.py` | one test stops five times in a loop |
| `test_sync.py` | one test hangs, and its `finally` hangs too; it is that of the first rating |

## How

As the first rating: `blind.sh` draws the order of the forms (`KEY.txt`), `type.py` types the keys, and each rater got `RATER_PROMPT.md` with its own number. `screens/` holds the screens from rater 1's folder, `ratings/` each report word for word, and `means.sh` prints `means.txt`.

## Limits

- A rater that typed `w` at the prompt saw the install paths. `venv` and `venv-rated` tell the two builds of purba apart, and do not say which holds the fix. Raters 2 and 3 say so in their reports.
- The screens print the names of the runners.
- purba ran up to four cases at once at the prompt, and pytest and oxitest ran one.
- Each rater read the screen as it stood at the end of the run, and saw no live terminal.
- The agent wrote the seeds. No real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
