# A blind rating of the line that reruns a run, and of an older command

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells". The questions are [#1912](https://github.com/kalonji-tools/purba/issues/1912) and [#1847](https://github.com/kalonji-tools/purba/issues/1847). Never merge.

## The forms

Each screen is a real run on Linux with CPython 3.12.15. Every form of purba is the wheel of `ea4aae30`, and a variable picks the form.

| the end of a run | what it prints for one failed case, and one that passed with an error under it |
|---|---|
| `failures` | `rerun 1 failed: purba @.purba/failed.q --random-seed N`, as on `main`. Where nothing failed, `rerun: purba --random-seed N` |
| `count` | `rerun 1 failed, 1 project error: …`, and the file holds both cases |
| `passed` | `rerun 1 failed, 1 passed with a project error: …`, and the file holds both cases |

| the older command | what it gives, once a later run has replaced the file |
|---|---|
| `silent` | the later run's failures, under the older seed, as the design of the seed left it |
| `says` | `.purba/failed.q holds the failures of another run, with --random-seed M, not N` |
| `newer` | `says`, then `: pass --random-seed M to run those` |
| `both` | `newer`, then `, or give the id of a test in place of @.purba/failed.q to keep N` |

pytest 9.2.0 with pytest-randomly 5.1.0, and oxitest 4.0.0 with `--serial`, are scored beside them.

## How

`ends/` holds one project for each runner: loguru's `test_add_option_format.py` as [#1840](https://github.com/kalonji-tools/purba/issues/1840) ported it, with one dot too few in what a test expects, and `test_shelf.py`, whose fixture raises as it ends. `older/` holds the project of the older command. `blind.sh` draws the orders into `KEY.txt`. `RATER_PROMPT.md` holds the prompt, `ratings/` each report word for word, and `means.sh` prints `means.txt`. `seedprobe.sh` prints every screen into `seedprobe.out`.

## The probes

- `pytest-lf.out`: `pytest --lf` runs a passed test again when its teardown raised.
- `pathprobe.sh`: a query that names a case and a file that does not parse keeps the error of the file on the screen.

## Limits

- The agent wrote the seeded faults and `test_shelf.py`. Only the loguru file is a real test, and no fresh context ported it again.
- The prompt asks what a run of the offered command covers. That points at the gap that the question is about.
- The screens name the runners. Rater 1's session held notes on purba, and it says that it used none.
- The raters are one model with one prompt.
