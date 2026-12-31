# A trial of `hides-a-module`, and of the words of a missing module

The issue is [#1965](https://github.com/kalonji-tools/purba/issues/1965). This branch starts at `4f00dbe8`, and is never merged.

[`crates/assertion/src/finder.rs`](../../crates/assertion/src/finder.rs) holds both checks. [`crates/execution/src/worker.rs`](../../crates/execution/src/worker.rs) calls them around the load.

| file | what it holds |
|---|---|
| [`probe.sh`](probe.sh) | 39 small projects, each run once. `site/` stands for `site-packages` |
| [`main.txt`](main.txt) | what they print on a wheel of `4f00dbe8`, on CPython 3.12.15 |
| [`trial.txt`](trial.txt), [`trial-3.13.txt`](trial-3.13.txt), [`trial-3.14.txt`](trial-3.14.txt) | the same on a wheel of this branch, on CPython 3.12.15, 3.13.18 and 3.14.4. Only the build of 3.13.18, from Nix, ships the standard package `test` |
| [`refuses-test.txt`](refuses-test.txt) | the projects with a `test`, on a wheel of `55c189e6`, which did not spare that name, on 3.13.18 and 3.12.15 |
| [`follow.sh`](follow.sh), [`follow.txt`](follow.txt) | each project that got a folder to add: the folder, and the run once it is added |
| [`installs.sh`](installs.sh), [`installs.txt`](installs.txt) | one project, installed by hatchling and by setuptools, as an editable install and as a copy |
| [`cost.sh`](cost.sh), [`cost.txt`](cost.txt) | the time of one run, `main` beside this branch |
| [`suite.txt`](suite.txt) | the counts of `tests/*.bats` and of the Rust tests on this branch |

Nothing ran on macOS.
