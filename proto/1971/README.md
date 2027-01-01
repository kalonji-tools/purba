# The tasks that an async case leaves: a prototype of the two checks

Throwaway. The base is `main` at `bc5d267c`. `crates/execution/src/watch/tasks.rs` holds the checks, and `worker/task.rs` calls them.

| switch | what it does |
|---|---|
| `PURBA_PROTO_MINE=flag` | the first check names each task that started while the test ran, as the record says |
| none | the first check names each task that the code of the test started, which a `ContextVar` tells |
| `PURBA_PROTO_KINDS=apart` | a replay adds a line of either check, when the case has one of the other |

- `wheel.sh <tree> <name> [fault]` builds a release wheel, and a venv for CPython 3.14.4, 3.13.13 and 3.12.15. Each venv also holds aiohttp 3.13.3, websockets 15.0.1 and cashews 7.6.0.
- `all.sh` runs each arm of [`suite/`](suite), the port of cashews and the debugger. Output: `raw/`.
- `mise exec -- suite.sh <tests> <venv> <fault venv>` runs the bats tests. Output: `raw/suite.txt`.
- `cost.sh` counts the instructions of `cost/`. Output: `raw/cost.txt`.
