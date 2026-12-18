# Notes of the ports

Each file had its own porter.

4 cases of the port pass: 2 in each file, none failed, refused or blocked. With the port of
test_add_option_format.py, the run counts 24 cases, and all 24 pass.

## tests/loguru/test_formatting.py

- `@pytest.mark.parametrize("colors", [True, False])` became two cases, `colors_true` and
  `colors_false`. Rule: "A case is `name = case(test, input=…, …)` at module level, named by its
  variable."
- Each case gives `writer=use(Writer)`. Rule: "A test with cases has no default, and each case
  names each input."
- The autouse fixture `reset_logger` yields, and it resets before and after the test. It became
  `@before(reset_logger)`, which resets before each case only. Rules: "A fixture whose function
  yields is refused before its case", and "`@before(fn)` … Use it to reset global state; nothing
  runs after a case, as its process ends."
- `pytest.raises(…) as e` became `raises(…) as e`, with the same `match=`. Rule: "`with
  raises(SomeError, match=r"…") as caught:` expects a raise. The checks may read `caught.value`."
- The check `isinstance(e.value.__cause__, TypeError if colors else AttributeError)` is not changed.
  Rule: "`assert isinstance(reading, T)` … and `T` is any expression." When I swapped the two
  types for a moment, both cases failed, so the check can fail.
- The type checkers made two changes, not FORM.md:
  - The fixture `writer` was a function with attributes, and pyright and ty cannot read those. It is
    now a class `Writer`, a sink that keeps each message. This test reads no message, so `read`
    and `clear` are left out.
  - `reset_logger` now imports `Core`, `Logger` and `context` from `loguru._logger`. Before, it
    read them as `loguru._logger.…`, and the checkers did not know that the submodule was loaded.
    It does the same steps as before.
- Type findings that I left (1 from pyright and 1 from ty for each line):
  - Line 13, `Logger.__init__(logger, …)`: the stub `loguru/__init__.pyi` gives `logger` its public
    class, and the checkers see `loguru._logger.Logger` as a different class. Only a cast or an
    ignore comment clears this. Both hide the line, and neither fixes it.
  - Line 33, `info(123, baz=456)`: the test gives a message that is not a string, on purpose,
    because that is what it tests. FORM.md says "declare the input `object`", but that rule is
    about the input of a case. It would not clear an error where the call is made.

## tests/click/test_termui.py

- In the original, `if test_item: assert … else: assert …` sat in the act, and each case took
  one way only. The runner refused both cases: "the branch … went one way" and "an assert ran in
  the act". Rules: "Each branch in it … goes both ways in a case, or is not there", and "An `assert`
  that runs in the act is refused". So each way is now a test of its own:
  - `test_progressbar_format_progress_line_with_show_func` has case `item_test` (`test_item="test"`)
    and checks `.endswith(test_item)`.
  - `test_progressbar_format_progress_line_with_show_func_of_none` has case `item_none`
    (`test_item=None`) and checks `.endswith(progress.format_pct())`.

  Each check has the same meaning as before. Rule: "`assert reading.endswith(x)` … take any
  expression as `x`; it is no expected value." The checks stay at the end of the `with`. Rule:
  "Checks at its end read under it."
- The parametrized values `"test"` and `None` are now the cases `item_test` and `item_none`. Each
  case names `runner` and `test_item`. Rule: "A test with cases has no default, and each case names
  each input."
- The fixture `runner(request)` became `runner()`, and each case takes it with `use(runner)`. Rule:
  "each parameter of a factory has a default". `request` had no default, and the fixture never used
  it. The test still takes `runner` and does not use it, as the original does.
- `_create_progress` and `item_show_func` are copied as they are. The runner prints `⚠ line … reads
  the private name _create_progress`. That is a report and does not change the verdict ("The run
  reports what a reviewer should see, and refuses none of it"), so the name stays as it was.
- pyright and ty find nothing in this file.

## tests/loguru/test_add_option_format.py

The port keeps every input and expected value. All 20 cases pass (`OUTPUT.txt`).

- **conftest.py:** the form has no conftest, so the test file holds its fixtures. loguru's autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **Each `pytest.raises`** becomes `raises` of the form, with the same type and `match=`.
