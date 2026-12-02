# Port notes

Run (`purba tests`, Python 3.12), exit 0:

```text
tests/test_filesink_watch.py::test_file_deleted_before_write_without_delay passed
tests/test_template_strings.py::test_template_string skipped: Template Strings not supported
2 cases: 1 passed, 1 skipped
```

pytest on the originals: 1 passed, 1 skipped. Inputs and expected values are unchanged.

## Where the port differs, and why

1. `@pytest.mark.skipif(cond, reason=...)` became `@purba.skip_if(cond, "...")`, same condition and reason, both by position (SKIP_IF.md).
2. The `tmp_path` fixture became `tempfile.TemporaryDirectory()` in a `with` (TESTS.md: "purba has no fixtures"). The expectation closes that `with` body, which TESTS.md allows.
3. The `writer` fixture became the helper `make_writer()`, its body copied as is (TESTS.md: "build each value ... in a helper that the test calls").
4. The autouse `reset_logger` fixture became a `contextlib.contextmanager` helper that resets before and after; the test body runs inside it. A teardown cannot follow the assert (TESTS.md: "The expectations come last"), so the `with` exit does it.
5. The helper is copied into both files: there is no conftest.

## Rules missing, wrong or unclear

- **Shared helpers.** No rule says where code shared by several test files goes (no conftest). I duplicated `reset_logger`.
- **Decorators on helpers.** TESTS.md refuses a foreign decorator on a test; it says nothing about helpers. `@contextlib.contextmanager` on a helper was accepted without a word.
- **Private-name warning, form.** TESTS.md shows the full dotted name (`dateutil.parser._parser._ymd`). A probe test with `core = loguru._logger.Core` printed only the bare part:
  `⚠ line 40 reads the private name _logger`
- **Private-name warning, scope.** My helpers read `loguru._logger.Core` and `loguru._logger.context`; no warning was printed. The rule says "a test that reads"; it does not say whether a helper the test calls counts.
- **Exit 0 with a skip.** The table says 0 = "every case passed"; `1 passed, 1 skipped` exits 0. SKIP_IF.md ("a skip never fails a run") implies it, but the table does not say it.

## What surprised me

- purba writes a `.purba/` folder (with a `.gitignore`) in `port/` on a run. TESTS.md names `.purba/failed.q` only in the rerun line. A mutant run (expected `"Test\nX"`) failed as it should and wrote `failed.q`; the next green run emptied the folder down to `.gitignore`.
- The failed-case output was clear: the assert, `expected 'Test\nX'`, `reading 'Test\n'`.
