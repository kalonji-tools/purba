# A prototype of the line for a file that changed side by side

The branch `proto/1974-changed-beside` prints the line that [side by side, purba charges no case with a changed file](https://github.com/kalonji-tools/purba/blob/ff5cb56e/docs/decisions/side-by-side-purba-charges-no-case-with-a-changed-file.md?plain=1#L50-L60) decides.
It answers [Side by side, purba charges no case with a changed file](https://github.com/kalonji-tools/purba/issues/1974).
The code is in `crates/execution/src/run.rs` and `run/tree.rs`, on `main` at `ff5cb56e`. Nobody reviewed it, and it has no test of its own.

It has two states:

- `fa8b6e7a` prints one line for each file, with the cases that ran at the file's last change, as the record says.
- The commit after it prints one line for the files that the same cases ran beside. A file that was made names the cases that ran as it was made, and a file with no such case names those of its last change. With `PROTO_1974_EACH=1` it prints one line for each file.

`PROTO_1974_CLOCKS=1` prints, for each file, whom its birth time and each way to read a start name.

| file in `raw/` | state | command | what it shows |
|---|---|---|---|
| `scenarios-linux`, `scenarios-linux-2` | `fa8b6e7a` | `scenarios.py` | the screen of each scenario |
| `macos` | `fa8b6e7a` | both scripts, in [a run on macOS 26.7.3](https://github.com/kalonji-tools/purba/actions/runs/53296591007) | the same on a Mac, and the writer named in 1,040 of 1,040 runs |
| `whom-linux`, `whom-linux-2` | `fa8b6e7a`, the commit after it | `whom.py` | the writer named in 120 of 120 and 160 of 160 runs |
| `grouped`, `each` | the commit after `fa8b6e7a` | `scenarios.py` | the two shapes, on the same modules |
| `suite`, `suite-again` | `fa8b6e7a` | `suite.sh` | the bats suite of `main`: 1,344 of 1,347 pass at a load of 60 to 90, and the other 3 pass three times of three alone |
| `rust` | the commit after `fa8b6e7a` | `mise run test:rust` | 888 Rust tests pass |

Linux is 7.3.9 on ext4 with CPython 3.14.4. macOS ran CPython 3.13.
