# Notes on the openfisca port

## Where the port differs, and why

1. **One module, `tests/openfisca/test_write_parquet.py`.** Rule: *a pipeline sits in one module*. Two files were refused:
   `[stage-of-another-module] it takes one_file_per_entity, a stage of tests/openfisca/test_write_parquet.py, …`.
   The stage replaces `@pytest.mark.order`.
2. **A plain function, not a `TestCase` method.** Rule: *a test is a plain function*.
3. **The stage returns `openfisca_survey_manager_location`, and the second test takes it as `location`.** Rule: *a stage returns a product*. Both tests still write into the installed package, as the original does. No rule forced another location.
4. `df.equals(df2)` became `… is True`, and `(… == […]).all()` became `list(table.columns) == […]`. Rule: *any other call is refused*.
5. `sum() == 2950` became `int(sum()) == 2950`. Rule: *`==` compares by type*. Output: `reading np.int64(2950) (int64) · why an int64 is not an int`.
6. `warns(FutureWarning, match=…)` wraps `set_table_in_survey`. Rule: *an unexpected warning fails the case*. pandas warns from openfisca's `tables.py:241`.

## Rules missing, wrong or unclear

- **Wrong, fixed after my report:** the runner charged its own `fork()` DeprecationWarning (`This process … is multi-threaded`, after pyarrow's `read_parquet`) to the case, so all three checks held and the case failed.
- **Unclear: "a thread other than the main one is alive"** counts only Python threads, not native ones.
- **Missing: state outside the run folder that is no input.** The runner watches only its start folder, and a stock must be an input. The tests write the parquet files, `fake.json` and `test_parquet.h5` into `site-packages/…/tests/data_files/`, and importing `paths.py` rewrites `config.ini` there. These files outlive the run, and the form neither sees nor restores them. A second run passes too.
- **Wrong (small):** FORM.md says the count line ends with `· … skipped`. When that count is 0, the run leaves it out.

## What surprised me

- The runner's main process prints `run.py:2787: DeprecationWarning: … multi-threaded, use of fork()` outside any case.
- A failed case shows the library's log, `set_table_in_survey FileNotFoundError : … fake.json`, normal on a first run.
- pyright reports two `Path`→`str` errors. The original has the same two, so I kept `Path`.
