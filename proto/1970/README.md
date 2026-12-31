# PROTOTYPE, throwaway: an async case on a loop of its own

The question of [purba runs an async test and an async fixture on a loop of its own](https://github.com/kalonji-tools/purba/issues/1970): does the record of the async case hold on today's execution, and what does it cost?

The code is in `crates/`, from `main` at `912c09ac`. Each file of `raw/` comes from a wheel of `6c7959fd`, on CPython 3.14.4 on Linux unless its name says otherwise.

`run.sh <purba> <out>` runs each folder of scenarios at once, in about 15 s. `show.sh <out>` prints what they gave.

| file of `raw/` | what gave it |
|---|---|
| `linux-*.txt` | `run.sh`, on CPython 3.12.14, 3.13.13, 3.14.4 and the free-threaded 3.14.10 |
| `main.txt` | `run.sh`, on the wheel of `main` at `912c09ac` |
| `macos-arm.txt` | `run.sh`, on macOS 26.7.3 with CPython 3.13.17, by `.github/workflows/proto-1970.yml` |
| `cashews.txt` | the port of cashews' `test_add_prefix.py` at `a9ebee08`, on CPython 3.13.13 |
| `suite.txt` | `tests/*.bats` |
| `rust.txt` | `cargo test --all-targets --workspace --no-fail-fast` |
| `types.txt` | ty, mypy and basedpyright on `types/good.py` and `types/bad.py` |
| `cost.txt` | `cost/count.sh` |
