# A prototype of the walk of the tree between two cases

The issue is [#1789](https://github.com/kalonji-tools/purba/issues/1789). This branch starts at `f328f799`, and is never merged.

[`crates/execution/src/run/tree.rs`](../../crates/execution/src/run/tree.rs) holds the walk. purba walks once after the load of a module, once after each case, and once more after the last replay of a case.

| variable | what it does |
|---|---|
| `PURBA_PROTO_FIELD` | `mtime` when unset, `ctime`, or `off` for no walk |
| `PURBA_PROTO_TIME` | when it is set, prints the time of each walk |

| file | what it does |
|---|---|
| `fields.py <folder>` | which acts change the size, the `mtime` or the `ctime` of a file |
| `scenarios/` | one module for each group of cases, run in a copy of the folder |
| `cost.sh <venv>` | 40 trivial tests in trees of 800, 20,000 and 60,000 files, with the walk off and on |
| `suite.sh <venv> <out>`, `sort.sh <out>` | purba's own wheel tests, and how many of them the walk charges |

## The rating

Three raters, each in a fresh context, score each line on criterion 8, "what the line tells". pytest 9.2.0 and oxitest 4.0.0, with `--serial`, stand beside the three forms.

| form | the line of a case that made a file |
|---|---|
| `says-what` | `[file-changed-in-tree] the case made sales.csv`, and the row `the case took sales, report` |
| `says-way-out` | the same, with `: write it in a temporary directory, or remove it in the act` at the end of the line |
| `says-kept` | `[file-changed-in-tree] the case made or changed sales.csv, which is kept`, with no row |

`says-kept` has the words of [an older prototype](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L41-L51), without the row. So a score does not say whether the words or the row moved it.

| file | what happens in it |
|---|---|
| `test_report.py` | a fixture makes a file |
| `test_settings.py` | the act changes a file |
| `test_orders.py` | the act moves a file, so it makes one and removes one |
| `test_thumbs.py` | the act makes 40 files |
| `test_mine.py` | a test that the rater writes |

`blind.sh` builds the folders and draws the letters, which `KEY.txt` holds. `RATER_PROMPT.md` is the prompt. `screens.sh` prints each screen into `screens/`. `means.sh` reads `ratings/`. `PURBA_PROTO_WORDS` picks the form.

## The scores of round 1

A round compares only with itself. Each cell is the mean, then each rater's score, as [`means.txt`](means.txt) holds them. [`ratings/`](ratings) holds each report word for word, and `own/` the notes and the test of each rater.

| form | report | settings | orders | thumbs | mine |
|---|---|---|---|---|---|
| `says-way-out` | 4.67 (5 4 5) | 3.33 (3 4 3) | 4.67 (4 5 5) | 4.33 (4 5 4) | 4.00 (4 4 4) |
| `says-what` | 4.00 (4 4 4) | 3.00 (3 3 3) | 3.00 (3 3 3) | 3.00 (3 3 3) | 3.00 (3 3 3) |
| `says-kept` | 2.00 (2 2 2) | 2.00 (2 2 2) | 2.33 (2 2 3) | 2.67 (2 3 3) | 2.00 (2 2 2) |
| pytest | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| oxitest | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |

What the raters say of the form that leads:

- **`put it back in the act` failed for all three.** They wrote the same bytes back, and the same line came again, because the time of the file still differs.
- **`in the act` is the wrong place where a fixture makes the file.** Two of the three removed the file in the `discard` of a stock, and that cleared the line too.
- **A temporary directory cleared the line on each file where a rater tried it.**
- **A second run finds the file that the first run left.** The line then says `changed`, or nothing at all, and no line tells the tester to delete the file.

All three also missed the line of the code that wrote the file, or said that no line warns of the next run. No form of this round prints either.

**Limits.** The screens and the imports name pytest, oxitest and purba, so only the three forms of purba are blind. The session of rater 2 had notes about purba, and it says that they hold no preference among the letters. The three raters are one model with one prompt.

## Round 2

[`round-2/`](round-2) holds its tests, its prompt, its key and its screens. `blind.sh <folder> <venv> <venv> 2` builds its blind folders. The person agreed to its three forms on 2026-12-30, in the agent's session.

| form | a file that the case made | changed | removed |
|---|---|---|---|
| `says-way-out` | `write it in a temporary directory, or remove it in the act` | `change a copy in a temporary directory, or put it back in the act` | no advice |
| `temporary-only` | `write it in a temporary directory` | `change a copy in a temporary directory` | `remove a copy in a temporary directory` |
| `put-back-first` | `delete it, then write it in a temporary directory` | `put it back, then change a copy in a temporary directory` | `put it back, then remove a copy in a temporary directory` |

Two things differ from round 1. `test_drafts.py` removes a file. And each rater runs each file two times in one folder, since round 1 found that the second run meets what the first one left.

### The scores of round 2

A round compares only with itself. Each cell is the mean, then each rater's score, as [`round-2/means.txt`](round-2/means.txt) holds them. [`round-2/ratings/`](round-2/ratings) holds each report word for word, and `round-2/own/` the notes and the test of each rater.

| form | report | settings | orders | thumbs | drafts | mine |
|---|---|---|---|---|---|---|
| `put-back-first` | 4.00 (4 4 4) | 4.67 (5 5 4) | 4.00 (4 4 4) | 4.00 (4 4 4) | 4.00 (4 4 4) | 4.00 (4 4 4) |
| `temporary-only` | 3.33 (3 3 4) | 3.33 (3 4 3) | 3.00 (3 3 3) | 3.33 (3 3 4) | 3.00 (3 3 3) | 3.00 (3 3 3) |
| `says-way-out` | 3.00 (3 3 3) | 2.33 (2 3 2) | 3.00 (3 3 3) | 3.33 (3 3 4) | 2.00 (2 2 2) | 3.00 (3 3 3) |
| pytest | 1.00 (1 1 1) | 1.33 (1 2 1) | 2.00 (2 2 2) | 1.00 (1 1 1) | 2.00 (2 2 2) | 1.00 (1 1 1) |
| oxitest | 1.00 (1 1 1) | 1.33 (1 2 1) | 2.00 (2 2 2) | 1.00 (1 1 1) | 2.00 (2 2 2) | 1.00 (1 1 1) |

What the raters say of `put-back-first`:

- **It is the only form that repairs the folder.** On settings, `put it back` also turned the test green that the first run broke.
- **On a second run, `put it back` is wrong for a file that the first run left.** All three say so. The file should be deleted, and purba cannot tell it from a file of the project.
- **`put it back, then …` has two readings:** the tester does it now by hand, or the test does it each time. All three saw both in this form, and rater 1 tried the second for a made file: the same line came again.

All three also missed the line of the code that wrote the file. No form of this round prints it.

**Limits.** The screens and the imports name pytest, oxitest and purba, so only the three forms of purba are blind. The session of rater 3 had notes about purba that name this check. The three raters are one model with one prompt.

## What the spec links

[`spec/`](spec) holds what the spec of the issue says that it measured, on Linux with CPython 3.14.4.

| file | what it holds |
|---|---|
| `probes.sh <venv>`, `probes.txt` | what purba prints for each case that the spec names |
| `fields.txt` | the output of `fields.py` |
| `cost.txt` | the output of `cost.sh`, each run |
| `suite.txt` | which of purba's own wheel tests the walk fails |

The probes show three faults of this prototype, which the build must not keep. A suppressed line still ends the replays. A case that ends by `os._exit` gets no row of its fixtures. And a start folder that is itself a virtual environment gets no walk.
