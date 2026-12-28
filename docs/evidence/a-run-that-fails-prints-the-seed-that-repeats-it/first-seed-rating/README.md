# A blind rating of the lines that name the seed of a run, and of the name of the setting

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells", and each name on criterion 9, "what the key tells". The issue is [#1911](https://github.com/kalonji-tools/purba/issues/1911).

## The forms

Each screen is a real run on Linux with CPython 3.12.15.

| form | what it is |
|---|---|
| `flag-only` | `--seed N` ends the `rerun` line, and a run with no `rerun` line ends with `seed N` |
| `flag-and-words` | the same, and `--seed N repeats the random values of this run` below it, or in place of `seed N` (`PURBA_PROTO_WORDS=1`) |
| `pytest` | pytest 9.2.0 with pytest-randomly 5.1.0, which keeps the order of the tests (`--randomly-dont-reorganize`) |
| `oxitest` | oxitest 4.0.0, with `--serial`. It has no seed |

Both forms of purba are the wheel of `d06eb8f6`. Its crates are those of `proto/1906-seeded-generators` at `a2c8fa57`, plus `--seed`, the two forms, the two refusals, and the rule `PURBA_PROTO_GIVEN=asked`: a seed that the module gives as it loads stays, directly or via a helper, and one that an import gives does not.

| refusal | what runs |
|---|---|
| `wrong-seed` | `purba --seed abc` |
| `project-seed` | `purba`, with `seed = 81` under `[tool.purba]` |
| `pytest-wrong-seed` | `pytest --randomly-seed=abc` |

The names are `seed`, `random-seed`, pytest-randomly's `randomly-seed` and Hypothesis' `hypothesis-seed`, each as a flag and in a variable.

## The tests

| file | what fails |
|---|---|
| `test_till.py` | a test that draws, in 8 runs of 10 |
| `test_basket.py` | a test of values that its module draws as it loads |
| `test_label.py` | a test that draws nothing |
| `test_queue.py` | a test that draws. The next one waits a minute, and the script types Ctrl-C after 3 s |
| `test_mine.py` | a failure that the rater wrote, in `own-seeds/` |

`seeds/` runs unchanged under each runner. `ported/` holds the settings of pytest and oxitest.

## How

- `blind.sh` builds the folder of each rater, and draws the order of the forms, the names and the refusals. `KEY.txt` holds the draw.
- `screen.py` runs a command in a terminal of its own, and a terminal emulator (pyte 0.8.2) gives the screen at the end.
- Each rater got `RATER_PROMPT.md` with its own number. It scored the names first, before it saw a screen.
- `ratings/` holds each report word for word, and `means.sh` turns the letters into forms, and prints `means.txt`.
- `screens/` holds the screen of each form for each file, from rater 1's folder, run again until a failure showed.

## Limits

- `blind.sh` drew the same order for raters 1 and 2, and `flag-and-words` came first for all three.
- The screens and the files name the runners. Rater 2 also had notes on purba in its context, and says that it saw no preference in them.
- No runner reads `--random-seed` or a wrong `PURBA_SEED`, so the names were judged on paper, before any screen.
- The settings of pytest turn its cache off, so `--randomly-seed=last` crashes here.
- The agent wrote the seeds. No real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
- Raters 2 and 3 say that a run that Ctrl-C ended had saved its failures. It had not: in a fresh folder, no `.purba/failed.q` exists after such a run. They read the file of an earlier run.
