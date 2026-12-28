# A blind rating of a fix for each gap in the lines of the seed of a run

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells". The issue is [#1913](https://github.com/kalonji-tools/purba/issues/1913). [The first rating](../1911/README.md) named the gaps.

## The forms

Each screen is a real run on Linux with CPython 3.12.15. Both forms of purba are the wheel of `357d2b6a`.

| form | what it is |
|---|---|
| `as-picked` | `--random-seed N` ends the `rerun` line, and `--random-seed N repeats the random values of this run` is below it, or alone where no `rerun` line prints |
| `with-fixes` | the same with "any random values", and `rerun: purba <the query typed> --random-seed N` above the words where no `rerun` line prints (`PURBA_PROTO_FIXES=1`) |
| `pytest` | pytest 9.2.0 with pytest-randomly 5.1.0, which keeps the order of the tests (`--randomly-dont-reorganize`) |
| `oxitest` | oxitest 4.0.0, with `--serial`. It has no seed |

| refusal | what runs |
|---|---|
| `wrong-flag` | `purba --random-seed abc` |
| `project-seed` | `purba`, with `random-seed = 81` under `[tool.purba]` |
| `wrong-variable` | `PURBA_RANDOM_SEED=abc purba` |

An empty `PURBA_RANDOM_SEED` reads as unset, as an empty `PURBA_IMPLICIT_ROOT` does. No rater saw it.

## How

As the first rating ran: the same test files in `seeds/`, the same settings in `ported/`, and `screen.py`. `blind.sh` draws the orders anew until no two raters share one, and until neither form of purba comes first for all three. `KEY.txt` holds the draw. `ratings/` holds each report word for word, and `means.sh` prints `means.txt`.

`screens/` holds the screen of each form for each file, from rater 1's folder, run again until a failure showed. `own-seeds/` holds the test that each rater wrote.

## The probes

Each runs on the wheel of `357d2b6a`, and `<name>.out` holds the output of each.

- `probes/again.sh` runs a test that reads the first name of a set of strings, with purba as it is, and started again with the seed of the run as `PYTHONHASHSEED` (`again.py`, a script around purba). Then it times both, 40 runs each, three times.
- `probes/unrun.sh` runs a module that purba refuses, one that does not parse, and one that draws and raises as it loads.
- `probes/given.sh` runs `probes/given/` under the seeds 81, 81 and 82: a seed that the module gives, one that a helper gives, one that a library gives as it loads, polars with and without a fixture that seeds it, two cases that draw from a generator at the top of the module, and a `default_rng()` in the test. `given-own.out` keeps only a seed that the module gives directly, `given-any.out` keeps each seed of a load, and `given-name.out` seeds each library by its name.

## Limits

- The refusals had one wording each, so their scores compare no alternative.
- The screens name the runners, and rater 1 had notes that name purba in its context. It says that it scored only what it ran.
- The settings of pytest turn its cache off.
- The agent wrote the seeds. No real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
