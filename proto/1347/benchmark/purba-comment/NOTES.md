# Port notes

Runs: `purba_tests.txt` (24 passed), `purba_tag_smoke.txt` (4 passed). A mutant of each assert shape failed.

## Where the port differs

1. **Fixtures became helpers** `reset_logger()` and `make_writer()`, called at the top of each test. Rule: a parameter with no default is a project error; no fixtures. The teardown reset is dropped: asserts come last, so no code follows them.
2. **parametrize became one test per case**: test_format 6, test_invalid_format 3, test_invalid_markups 5, test_markup_in_field 2. Rule: no parametrize. Inputs and expected values are unchanged.
3. **pytest.raises became try/except** into `error = None`, then `isinstance(error, TypeError)`, `str(error) == "…"` for the anchored `^…$` match, and `" most likely a mistake" in str(error)` for the `.*` search. Rule: `[foreign-framework]`.
4. **`@pytest.mark.smoke` became `# purba: tag[smoke]`**. Rule: `[foreign-decorator]`. dateutil registers `smoke` with no meaning; purba refuses an empty meaning, so I wrote one.
5. **test_YMD_could_be_day became 4 tests**, one per state, each tagged smoke. Rule: `[assert-before-expectation]`. A bare `assert ymd.has_month` became `is True` (`[not-one-comparison]`), which is stricter than truthiness.

## Rules missing, wrong or unclear

- **No rule says how to expect an exception**, but purba knows the try/except form: `the try at line 16 expects TypeError, and the statement did not raise it`.
- **No rule for teardown** or for setup that every test shares.
- **`in` is not named** as an operator, but it works: `expected  to contain ' most likely a mistakes'`.
- **Private names:** the rule says "a test that reads". A helper that reads `loguru._logger` gets no line. The same read in a test prints `⚠ line 5 reads the private name _logger`, a short name; an import prints the full `dateutil.parser._parser._ymd`.
- **QUERY.md shows one form**, `the nearest name is …`. Others differ: `[tool.purba.tags] holds no tag "fast"; did you mean "smoke"?` and `--help names no test; the nearest is tests`.
- **The original dateutil file showed three refusals**; `[assert-before-expectation]` showed only after I fixed them. A porter learns the errors in two rounds.
- **An empty tag meaning** printed `0 cases; 1 project error`, exit 4. Exit 2 ("no case ran") fits too.

## Surprises

- One tag comment above a blank line blocked every test of the file: `5 cases: 5 blocked; 3 project errors`.
- All tests share one process. A probe with no reset printed loguru's stderr log into the run, with a traceback through purba's `_main`.
