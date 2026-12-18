# Notes of the two ports

Each file had its own porter.

## loguru, `tests/loguru/`

The port keeps every input and expected value. All 20 cases pass (`OUTPUT.txt`).

- **conftest.py:** the form has no conftest, so the test file holds its fixtures. loguru's autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **Each `pytest.raises`** becomes `raises` of the form, with the same type and `match=`.

## click, `tests/click/`

- The four parametrized items are four module-level `case(...)` lines, named `both_closed`, `both_open`, `min_only` and `max_only` instead of pytest's ids. Rule: "A case is `name = case(test, input=…, …)` at module level, named by its variable."
- The `get_help_record` call moved up, before the first check. Rule: "The act ends at the first check, and only checks follow it." The verbatim body was refused at run time: "an assert ran in the act".
- The dict check `== {"default": "2", "range": expect}` became three checks: the key set is `{"default", "range"}`, `default` is `"2"`, `range` is `expect`. Together they hold exactly when the dict is equal. Rule: "An input inside a list, tuple, set or dict computes the expected value". The runner refused the dict form: "the expected value computes `{'default': '2', 'range': expect}`".
- The keys are read with `extra.get(...)`, not `extra[...]`: pyright flags `extra["default"]` (reportTypedDictNotRequiredAccess, `OptionHelpExtra` is `total=False`).
- A new check `record is not None` comes before `expect in record[1]`. `get_help_record` returns `tuple[str, str] | None`, and pyright and ty both flag `get_help_record(context)[1]`. The form allows no other guard: a branch must go both ways in a case ("Each branch in it … goes both ways in a case, or is not there"), and "An `assert` that runs in the act is refused". The original fails with a TypeError on `None`; the port fails this check.
- The inputs carry annotations (`click.IntRange`, `str`), so the runner and the type checkers read each case's inputs. Rule: "the runner checks each input's type when it can read the annotation."
- `import pytest` is gone; the test imports only `case` from `cases`. Rule: "only what a test needs."
