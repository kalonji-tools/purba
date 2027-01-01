# PROTOTYPE, throwaway: a stock that the cases of a run share

It answers [The cases of a run can share one stock](https://github.com/kalonji-tools/purba/issues/1972), and never merges.

## A stock class that a function makes

It answers [Two stock classes that one function makes share a key, so a change to one blocks the cases of the other](https://github.com/kalonji-tools/purba/issues/1946).

| command | what it writes |
|---|---|
| `bash proto/1972/wheel.sh <tree> <name>` | the release wheel of a tree, and a venv for CPython 3.14.4, 3.13.13 and 3.12.15, in `/tmp/claude-1972` |
| `bash proto/1972/made.sh <name>` | `raw/made-<name>-<version>.txt`, the three files of `made/` on that wheel |
| `mise exec -- bash proto/1972/suite.sh tests <venv> <fault venv> [files]` | the bats files on that wheel |

`raw/made-main-*.txt` ran on a wheel of `main` at `06eda900`, `raw/made-refuse-*.txt` on one of `8a666680`, and `raw/made-share-*.txt` on one of `47ef9f3a`. Each ran on Linux.

## The stock that the cases share

The code is in `crates/` of this branch: `fixtures/src/shared.rs`, `execution/src/worker/stock.rs` and `execution/src/run/shared.rs`.

| command | what it writes |
|---|---|
| `proto/1972/shared/run.sh late <venv> <folder>` | `raw/shared-late.txt`: the eight orders of a late change, from the [blind rating](../../docs/evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/scenarios.py) |
| `proto/1972/shared/run.sh lines <venv> <folder>` | `raw/shared-lines.txt`: each line and each life that the record decides |
| `proto/1972/shared/run.sh open <venv> <folder>` | `raw/shared-open.txt`: what the record leaves open |
| `<venv>/bin/python proto/1972/shared/signals.py <venv>/bin/purba <folder>` | `raw/shared-signals.txt`: interrupts, and a SIGKILL to purba |
| `proto/1972/shared/count.sh <perf> <core> main=<purba of main> share=<purba of this branch>` | `raw/shared-cost.txt`: the user instructions of two runs, in millions. `cost.py` measures the time instead, which other work on the machine changed |
| `ty`, `mypy` and `basedpyright` on `types/test_types.py` | `raw/types.txt` |
| `bash proto/1972/fault.sh <tree> <name>` | the wheel with the feature `fault`, which some bats files need |
| `<venv>/bin/purba --random-seed 81` in a project that holds `words/test_w.py` | `raw/shared-words.txt` |

Each output ran on Linux with CPython 3.14.4, unless its name says another version.

`raw/suite.txt` and `raw/rust.txt` hold the results of the bats files and of the Rust tests. The wheel of each is that of `47ef9f3a`. `raw/shared-cost.txt` compares it with a wheel of `main` at `06eda900`.
