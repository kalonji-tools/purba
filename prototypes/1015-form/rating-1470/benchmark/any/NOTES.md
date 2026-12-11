# Notes on the openfisca port

## Where the port differs, and why

- The `unittest.TestCase` class is gone (rule: a test is a plain function). The test returns `data_dir` and is the stage `one_file_per_entity` (rule: stages), which replaces `pytest.mark.order`. Test 2 takes it with `use(…)` and reads `household.parquet` from it, the same file.
- `assert df.equals(df2)` became `… is True`, and `(table.columns == […]).all()` became `list(table.columns) == […]`. Rule: any other call is refused. Runner: `line 44: a check compares a reading with the value you expect…`.
- `.sum()` became `.sum().item()`. Rule: `==` compares by type. Runner: `why an int64 is not an int`. I did not use `int()`, which would cut off a fractional sum.
- `set_table_in_survey` sits in `with warns(FutureWarning, match=…)`. Rule: a warning that the test does not expect fails the case.

## Rules that are missing, wrong or unclear

- **Unexpected warning: wrong, now fixed.** The runner failed a case for its own `fork()` warning in a process that pyarrow made multi-threaded; it was fixed after I reported it.
- **Replay: unclear.** The replay rule counts threads with `threading.enumerate()`, so it misses native threads.
- **"Each stage's act runs once": wrong across modules.** The stage runs again in the file that imports it, and counts again: `23 cases` for 22 written.
- **A stage from another module: missing for type checkers.** ty: `Cannot resolve imported module test_write_parquet`. Pyright finds it.
- **Stocks: unclear.** The code writes config.ini, parquet, json and h5 files into its site-packages folder. No rule says if such a file is a stock. The runner watches only `form/`, so this state is unseen and stays between runs, as in the original.

## What surprised me

- The runner printed its own `run.py:2792: DeprecationWarning: … multi-threaded …` into the report.
- With the output sent to `form/OUTPUT.txt`, the runner failed the stage: `the case made or changed OUTPUT.txt`. It blamed the case for its own output. I now write the output outside `form/`, then move it in.
- Pyright: two errors, `Path` is not assignable to `str` (`config_files_directory`). The original passes a `Path` too, and I kept it.
