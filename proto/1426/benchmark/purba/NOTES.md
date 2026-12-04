# Port notes

## Where the port differs, and why

- **Fixtures become helpers** (TESTS.md, "a parameter that has no default"). `writer` is `make_writer()`; the autouse `reset_logger` is `reset_logger()`, called at the start of each test. The reset after each test is dropped: the next test resets first.
- **Parametrize becomes one test per case** (TESTS.md, "Each test is one case"). 21 pytest cases are 21 purba tests, such as `test_format_a`..`test_format_f`. The shared act is a helper.
- **`pytest.raises` becomes the helper `add_error`**, which returns the exception. The test checks `isinstance(error, T)` (TESTS.md, the four forms). `match=r"^...$"` becomes `str(error) == "..."`; `match=r".* most likely a mistake"` becomes `" most likely a mistake" in str(error)`.
- **`test_YMD_could_be_day`** stays one test with `# purba: suppress[assert-before-expectation]` (SUPPRESSIONS.md). Its last assert becomes `assert ymd.could_be_day(31) is True`, because purba refuses it with `[not-one-comparison] line 29 is not one comparison`. That is stricter than truthiness, and it passes.
- **Mark `smoke`** becomes `# purba: tag[smoke]`, registered in `[tool.purba.tags]`. dateutil gives the mark no meaning, so I wrote one; TAGS.md refuses an empty meaning.

## Rules that are missing, wrong or unclear

- **Wrong: "A name bound to a literal also works."** A module constant was refused: `[computed-expected] line 128 computes MARKUP_ERROR, and an expected value is a literal`. A probe with `expected = "a"` in the test body, then `assert helper() == expected`, got `[computed-expected] line 6 computes expected`. The name passes only when the other side is a literal. The message says "computes" of a name bound to a literal.
- **Unclear: which asserts are expectations.** In a test with a suppressed `assert-before-expectation`, only the last assert was judged. `assert ymd.has_month` on line 10 was not refused. The rules do not say that a check of the expectations skips asserts in the act.
- **Missing: six suppressible checks are not described**, such as `name-bound-again` and `swallowed-raise`. `ymd` is bound twice and `add_error` swallows a raise; neither fired, and I cannot tell if one should.
- **Missing: no rule says how to check a raise.** `pytest.raises` is a foreign framework, so I wrote a helper.

## What surprised me

- The suppression warning names only line 10, the first assert in the act.
- The private-name warning names lines 7 and 27 (calls), not line 1 (import).
- purba writes `.purba/.gitignore` and removes `.purba/failed.q` after a green run; no rule says so.
