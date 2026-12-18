# Notes of the ports

Each file had its own porter.

All 4 cases of the two ports pass: 2 in each file. The whole run is `24 cases: 24 passed · 0 failed · 0 refused · 0 blocked`, and the other 20 cases come from `tests/loguru/test_add_option_format.py`, which I did not change. No test suppresses a check.

## tests/loguru/test_formatting.py

- **Parametrize → two cases.** `@pytest.mark.parametrize("colors", [True, False])` is now `colored` and `not_colored`. Rule: "A case is `name = case(test, input=…, …)` at module level, named by its variable."
- **The class of the cause is an input.** The original checks `isinstance(e.value.__cause__, TypeError if colors else AttributeError)`. The port checks `isinstance(caught.value.__cause__, cause)`, and each case gives `cause=TypeError` or `cause=AttributeError`. Rule: "A computed `T` is refused … or take the class as an input", and "An input that `isinstance` takes as `T` takes a class's name … in every case."
- **`pytest.raises` → `raises`.** The port uses the same type and the same `match=`, and the check reads `caught.value`. Rule: "`with raises(SomeError, match=r"…") as caught:` expects a raise. The checks may read `caught.value`."
- **The autouse `reset_logger` → `@before(reset_logger)`.** The code before the `yield` is kept, and the reset after it is dropped. Rule: "A fixture whose function yields is refused", and "`@before(fn)` … Use it to reset global state; nothing runs after a case, as its process ends."
- **The fixture `writer` → `use(Writer)` in each case.** Rule: "A test with cases has no default, and each case names each input." `Writer` is a class with the API of the conftest function (`written`, `read`, `clear`, and a call). FORM.md does not require this change, because a class can be a factory (`use(Shop)`). I made it because both type checkers reject attributes set on a function. `import loguru._logger` is there for the same reason: without it, both checkers say that `_logger` may not be imported.
- **Type-checker findings that remain (1 in pyright, 1 in ty, for each of these lines):**
  - Line 15, `loguru.logger.__init__(loguru._logger.Core(), …)`: loguru's stub `__init__.pyi` declares no `Logger.__init__`, so both checkers expect 0 arguments. This is the conftest reset as it is. loguru has no public reset, and a `# type: ignore` would only hide the finding.
  - Line 41, `.info(123, baz=456)`: the message is not a `str` on purpose, because that is what the test checks. FORM.md's way to pass a wrong type on purpose ("declare the input `object`") applies to a case's input, and 123 is a literal in the act. An `object` input would still be flagged at the call: pyright flags `test_add_option_format.py:113` for that reason.

## tests/click/test_termui.py

- **Parametrize → two cases.** `@pytest.mark.parametrize("test_item", ["test", None])` is now `item` and `no_item`. The rule is the same as in the loguru file.
- **The `if test_item:` that chose between two asserts is gone.** Now one check, `progress.format_progress_line().endswith(ending)`, is at the end of the `with`, and each case gives `ending`. Rule: "Each branch in it … goes both ways in a case, or is not there", and "The act ends at the first check, and only checks follow it."
- **`endswith(progress.format_pct())` → the literal `"  0%"`.** Rule: "A computed expected value is refused … write `assert total == 2400`, or take `total` as an input", and "An input that a check uses as its expected value takes a literal in every case." `"  0%"` is what `format_pct()` gives for this 10-item bar at position 0, which I measured with the click 8.5.1 in `app/`. This changes what the check means: the original passes whatever text `format_pct()` makes, and the port fails if click changes that text. In the `item` case, the expected value was `test_item` itself. Now it is `ending="test"`, because one check serves both cases.
- **The check reads under the open bar**, the same as in the original. Rule: "Checks at its end read under it."
- **The fixture `runner` → `def runner() -> CliRunner`, given as `use(runner)` in each case.** The pytest-only `request` parameter is dropped, because it is not used and "a factory parameter with no default" is refused. The test does not read `runner`, and the original does not read it either.
- **`_create_progress` is kept as it is** and is called in the act. Its loop runs two rounds in each case, so it obeys "Each loop runs at least one round." Under each case, the runner prints `⚠ line 27 reads the private name _create_progress`. A `⚠` never changes the verdict, so I kept the original name.
- **The inputs are annotated** (`runner: CliRunner, test_item: str | None, ending: str`), so the runner can check the type of each input.
- **Type checkers:** pyright and ty find nothing in this file.

## tests/loguru/test_add_option_format.py

The port keeps every input and expected value. All 20 cases pass (`OUTPUT.txt`).

- **conftest.py:** the form has no conftest, so the test file holds its fixtures. loguru's autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **Each `pytest.raises`** becomes `raises` of the form, with the same type and `match=`.
