# Which cause does purba name when two readings of one expectation differ?

A throwaway prototype of [#1915](https://github.com/kalonji-tools/purba/issues/1915), over `main` at `ed50e64b`. It is never merged.

`PURBA_PROTO_TELL` picks the candidate, in [`crates/execution/src/proto.rs`](../../crates/execution/src/proto.rs). With none, purba does as `main` does.

| value | what purba does after two readings differ |
|---|---|
| `both` | names both causes |
| `acts` | compares the `repr` of each local value of the test in the case and in each replay, before any reading, with each address taken out ([`crates/assertion/src/proto.rs`](../../crates/assertion/src/proto.rs)) |
| `again` | runs the test up to `PURBA_PROTO_AGAIN` times in order and as often with the expectation alone, in turn, and ends at the first reading that differs from the first of its kind |

`PURBA_PROTO_STATS` prints the cause, the extra runs and their time to stderr.

| script | output | what it does |
|---|---|---|
| `count.sh`, which calls `one.sh` | `raw/count.txt` | counts the cause that `again` and `acts` name, 40 to 600 runs for each scenario |
| `cost.sh` | `raw/cost.txt` | times the extra runs, and 200 tests in which no reading differs |
| `leaves.sh` | `raw/leaves.txt` | counts the rows that the act leaves in a file |
| `screens.sh` | `raw/screens.txt` | prints the screens |

Each script needs `PURBA`, the command of a wheel of this branch. They ran on 2026-12-28, on Linux x86_64 with 22 cores and CPython 3.12.15. `count.sh` ran 12 at a time.

`raw/main.txt` holds 40 runs of six modules on a wheel of `main`'s crates, by a loop that is not in this folder. `test_second_run.py` there is `test_once.py` here, with a fixed path for its file. A seventh module, `test_port.py`, is left out: it could not bind its port again after its first run.

`count2.sh` and `raw/count2.txt` came after the first commit. In `race`, two threads are among the test's local values, and `acts` saw their `repr` differ. `race_no_local` has the same race with no thread there.
