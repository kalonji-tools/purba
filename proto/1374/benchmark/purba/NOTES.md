# Port notes

## Where the port differs, and why

1. **Fixtures became helpers.** Each test first calls `reset_logger()` and `make_writer()`, which are in the test file. TESTS.md: "purba has no fixtures". pytest reset the logger before AND after each test. The port resets it before only, because purba has no teardown. Because every test resets first, the tests stay isolated.
2. **Each parametrize case became its own test** (`test_format_a`..`_f`, `test_invalid_format_int/_float/_object`, five `test_invalid_markups_*`, `test_markup_in_field_colorize/_no_colorize`). TESTS.md: "no parametrize yet". An assert in a loop is `[assert-before-expectation]`. Both runners count 21 cases.
3. **`pytest.raises` became `try/except` + `assert isinstance(error, T)`** (`[foreign-framework]`). For `match=`, the port adds `assert re.search(<same pattern>, str(error)) is not None`, because pytest's `match` uses `re.search`.
4. **`test_YMD_could_be_day`** stays one test with `# purba: suppress[assert-before-expectation]`. It carries `# purba: tag[smoke]`, and `[tool.purba.tags]` registers `smoke`. Only the last assert changed, to `... is True`. The bare original gave `project error: [not-one-comparison] line 29 is not one comparison`.

## Rules missing, wrong or unclear

- **No rule tells how to check a raise.** `pytest.raises` is foreign, and TESTS.md gives no purba form.
- **Six suppressible checks have no definition:** `name-bound-again`, `swallowed-raise`, `patched-name`, `mock-without-spec`, `iterator-read`, `type-alone`. Line 27 binds `ymd` again, but `name-bound-again` did not fire. A test whose only expectation is `isinstance(...)` did not get `type-alone`. I cannot tell whether these checks did not apply or did not run.
- **The rules do not say which asserts must be "one comparison".** A run showed that purba checks only the last assert. It accepted the bare asserts in the act, such as `assert ymd.has_month`.
- **Private names:** `loguru._logger.Core` in the helper `reset_logger` printed no warning, but `_ymd` in the test did. The rule does not say whether a helper counts, or only a name imported from a private module.
- **A failed act assert does not print "the expected value and the reading".** When I made line 10 false, purba printed only `failed` and `assert ymd.has_year`. This is probably right for a bare assert, but no rule says so.

## Surprises

- The suppression warning names only `line 10`, but ten asserts ran in the act.
- The private-name warning prints once for each line that reads `_ymd` (lines 7 and 27), and not for the import.
- purba writes a `.purba/` folder (with a `.gitignore`) into the project, and deletes `failed.q` after a clean run.
