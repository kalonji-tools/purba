# Port notes

The 21 pytest cases are now 24 purba tests, with the same inputs and expected values. `purba tests`: 24 passed. `purba 'tag(smoke)'`: 4 passed. Both exit 0 (`run-tests.txt`, `run-tag-smoke.txt`).

## Where the port differs

- **Fixtures become helpers** (TESTS.md, "purba has no fixtures"). `new_writer()` resets the logger, then builds the writer. The reset after the test is dropped, because each test resets first.
- **Each parametrize case becomes its own test**, such as `test_format_a`..`f` (no parametrize; "a loop … is still one case").
- **`pytest.raises` becomes the helper `add_error()` plus `isinstance`.** `match=` becomes `re.search(…) is not None` (no other test framework; one comparison).
- **The dateutil test is split into 4 tests, one per state.** Each test has `@purba.tag("smoke")` (assert-before-expectation). So `tag(smoke)` picks 4 cases, not 1.
- **A bare `assert x` becomes `assert x is True`** (not-one-comparison).
- **`smoke` needs a meaning.** dateutil gives none. I wrote `"a fast check of core behaviour"` (TAGS.md, "a string that is not empty").

## Rules missing, wrong or unclear

1. **Missing: how to expect an exception.** There is no rule for this, so `add_error` is my workaround. If `logger.add` stops raising, the test is blocked, not failed: `project error: [second-path] line 17 reaches line 8 of add_error, which did not run`.
2. **Wrong: a block prints as `project error:`.** TESTS.md lists `blocked: <why>` as a line. But assert-before-expectation, which "blocks the case as it runs", printed `project error: [assert-before-expectation] line 11: …`. No case printed `blocked:`.
3. **Missing: exit code 2.** `purba tests` with no `tests/` folder printed `0 cases`, exit 2, with no `purba:` message. The exit-code table has no 2, and QUERY.md says a term that names nothing exits 3.
4. **Unclear: does a private read in a helper count?** `loguru._logger.Core()` in a helper gave no ⚠ line. In a test body, it gave `⚠ line 17 reads the private name _logger`, which is not the full dotted path that TESTS.md shows.
5. **Missing: the `[foreign-framework]` code.** TESTS.md says a test that uses another framework is refused, but does not give this code. purba printed `[foreign-framework] line 1 imports pytest, and a test module imports no other test framework`.

## What surprised me

- On the unported files, each test got all its reasons on one line. Useful.
- A test with an unregistered tag printed before a test above it in the file.
