# Prototype of the warning filters, throwaway

The code is in `crates/`, on top of `main` at `d7706a3a`. Each output in `raw/` comes from a wheel of the `crates/` of this commit, except each file with `main` in its name, which comes from a wheel of `d7706a3a`.

| file | what made it |
|---|---|
| `raw/spec-*.txt` | the tests of `spec/`, on CPython 3.12.15 |
| `raw/312.txt`, `313.txt`, `314.txt`, `314t.txt`, `main-312.txt` | `run.sh <venv> <folder>`: `# c` is `cases/`, and `# r` and `# e` are the folders `filter-cases` and `filter-escapes` of the evidence of the record, with a `pyproject.toml` |
| `raw/points-*.txt` | the tests of `points/`, on CPython 3.12.15 |
| `raw/cost-312.txt` | `cost/`, and 480 tests that each add two lists; load of the computer in line 1 |
| `raw/race-314t.txt` | `race.py` as `test_race.py`, 400 runs, 5 at a time |
| `raw/suites.txt` | the wheel tests and the Rust tests of `main` |
