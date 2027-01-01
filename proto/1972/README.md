# PROTOTYPE, throwaway: a stock that the cases of a run share

It answers [The cases of a run can share one stock](https://github.com/kalonji-tools/purba/issues/1972), and never merges.

## A stock class that a function makes

It answers [Two stock classes that one function makes share a key, so a change to one blocks the cases of the other](https://github.com/kalonji-tools/purba/issues/1946).

| command | what it writes |
|---|---|
| `bash proto/1972/wheel.sh <tree> <name>` | the release wheel of a tree, and a venv for CPython 3.14.4, 3.13.13 and 3.12.15, in `/tmp/claude-1972` |
| `bash proto/1972/made.sh <name>` | `raw/made-<name>-<version>.txt`, the three files of `made/` on that wheel |
| `mise exec -- bash proto/1972/suite.sh tests <venv> <fault venv> [files]` | the bats files on that wheel |

`raw/made-main-*.txt` ran on a wheel of `main` at `06eda900`, and `raw/made-refuse-*.txt` on a wheel of this commit. Each ran on Linux.
