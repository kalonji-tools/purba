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
