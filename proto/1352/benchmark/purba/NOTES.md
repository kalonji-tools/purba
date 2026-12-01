# Port notes

pytest: 21 passed (`-m smoke`: 1). purba: `24 cases: 24 passed`, and `tag(smoke)`: `4 cases: 4 passed`, both exit 0 (`run_tests.txt`, `run_tag_smoke.txt`).

## Where the port differs

1. **The fixtures are now helpers** (TESTS.md, "no fixtures"). Each test calls `reset_logger()` and `make_writer()` first. purba refused the original with "the parameter writer has no default". I dropped the fixture's second reset, which ran after the test, because nothing can follow the expectations.
2. **Each parametrize case is now its own test,** so 8 functions became 20 tests. An `all()` over the cases was refused: "[computed-expected] line 35 computes n".
3. **`pytest.raises` is now `try`/`except Exception`,** then `assert isinstance(error, T)`. Each `match` keeps its regex: `assert re.search(..., str(error)) is not None`. The rule is [foreign-framework]. A wrong exception type now gives `failed`, not an error.
4. **dateutil's test is now four tests,** one for each state, and each is tagged `smoke`. purba blocked the original with "[assert-before-expectation] line 11: … one test checks one state". So `tag(smoke)` picks 4 cases, not 1.
5. **A bare `assert ymd.x` is now `… is True`** ([not-one-comparison]). The values are bools.
6. **I wrote the meaning of `smoke`.** dateutil gives none, and TAGS.md refuses an empty one.

## Rules missing, wrong or unclear

- **No rule shows how to expect an exception.** Yet purba knows the `try` form: "the try at line 130 expects Exception, and the statement did not raise it".
- **QUERY.md says a term that names nothing exits 3.** I registered `smoke` and tagged no test. `tag(smoke)` then printed "smoke under [tool.purba.tags] is a tag that no test carries / 0 cases; 1 project error" and exited 4. TAGS.md says "the run fails", which is not exit 1 either.
- **The private-name ⚠ skips helpers.** `loguru._logger` read in `reset_logger()` gets no warning. The same read in a test does: "reads the private name _logger", a short name, while `_ymd` is named in full.
- **[foreign-framework] is per module, not per test.** `import pytest` refused every test in the file.
- **[foreign-decorator] does not say it applies only to tests.** `@contextlib.contextmanager` on a helper ran.
- **No rule says where teardown goes.**

## Surprises

- A check against None prints "expected  is not None (NoneType)".
- A failed case prints every failing expectation.
- purba writes a `.purba/` folder into the project.
