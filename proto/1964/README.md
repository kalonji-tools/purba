# A trial of the folders on `sys.path`

The issue is [#1964](https://github.com/kalonji-tools/purba/issues/1964). This branch starts at `b751dbd9`, and is never merged.

[`crates/assertion/src/folders.rs`](../../crates/assertion/src/folders.rs) holds the dial `pythonpath`, the check of its folders, the base folder of a module and the change of `sys.path`. [`crates/assertion/src/load.rs`](../../crates/assertion/src/load.rs) names the module from its base folder.

| file | what it holds |
|---|---|
| [`probe.sh`](probe.sh), [`extra.sh`](extra.sh) | 31 small projects, each run once |
| [`main.txt`](main.txt) | what they print on a wheel of `b751dbd9`, on CPython 3.12.15 |
| [`trial.txt`](trial.txt), [`trial-3.14.txt`](trial-3.14.txt) | the same on a wheel of this branch, on CPython 3.12.15 and 3.14.4 |
| [`suite.txt`](suite.txt), [`rust.txt`](rust.txt) | the counts of `tests/*.bats` and of the Rust tests on this branch |
| [`no-pythonpath.diff`](no-pythonpath.diff) | the tests without the `PYTHONPATH` that only named the folder of the test module |
| [`cost.sh`](cost.sh), [`cost.txt`](cost.txt) | the time of one run, `main` beside this branch, in two passes |

The test that fails in each run of the suite is [an open bug](https://github.com/kalonji-tools/purba/issues/2012), and it failed 24 of 24 times on `main` on the same machine.
Each other test that fails after `no-pythonpath.diff` needs the variable for something else: a `sitecustomize.py`, or a test in a subfolder that imports a module of the root.

Nothing ran on macOS or on CPython 3.13.
