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
