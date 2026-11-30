# Port notes

pytest ran 21 cases; purba runs 24, all passing, because the dateutil test became 4. `run_tests.txt` and `run_smoke.txt` hold both runs.

## Where the port differs, and why

1. **Fixtures become helpers.** `reset_logger()` and `make_writer()` run at the top of each test (TESTS.md: no fixtures). The reset after each test is gone, because only expectations may follow an expectation.
2. **parametrize becomes one test per case**, such as `test_format_a`. Each input and expected value is a literal (no parametrize; `[computed-expected]`).
3. **`pytest.raises` becomes try/except** (`[foreign-framework]`). The test sets `error = None` and catches the same type. Then it asserts `isinstance(error, TypeError)` or `re.search(<same pattern>, str(error)) is not None`.
4. **The dateutil test splits into four tests, one per state.** Each one repeats the earlier `append` calls (`[assert-before-expectation] line 8: an assert ran in the act`). A bare `assert x` becomes `assert x is True` (`[not-one-comparison]`). This check is stricter, and it passes, so the values are bools.
5. **`@pytest.mark.smoke` becomes `@purba.tag("smoke")`** on all four. It is registered in `[tool.purba.tags]`.

## Rules missing, wrong or unclear

- **No rule says how to check that a call raises.** purba accepted try/except. TESTS.md does not say whether an `except` branch is a second path.
- **No rule covers cleanup after the expectations**, except a `with` block.
- **A tag needs a meaning, and dateutil's `markers = ["smoke"]` gives none.** I wrote one.
- **The `@file` query is not documented.** The rerun line prints `purba @.purba/failed.q`, but QUERY.md has no `@file` term.
- **Does a helper's private read count?** TESTS.md says "a test that reads a private name". My helper reads `loguru._logger` and gets no warning. In a probe test body, the same read printed `⚠ line 9 reads the private name _logger`. That warning gives the short name. For dateutil, purba gives the full path.
- **An unregistered tag has no bracketed code.** It prints `project error: [tool.purba.tags] holds no tag "smoke"`. Other refusals have codes, such as `[foreign-decorator]`.

## What surprised me

- On the original dateutil test, purba showed only `[not-one-comparison] line 30`. `[assert-before-expectation]` showed up at run time, after that fix. A port needs two rounds.
- `[computed-expected]` says a literal is needed "**until purba has cases**". TESTS.md does not say "until".
- A run in which every case passes deletes `.purba/failed.q`. After that, `purba @.purba/failed.q` exits 3 with "cannot read".
