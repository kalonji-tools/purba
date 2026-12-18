# Notes of the two ports

Each file had its own porter.

## loguru, `tests/loguru/`

The port keeps every input and expected value. All 20 cases pass (`OUTPUT.txt`).

- **conftest.py:** the form has no conftest, so the test file holds its fixtures. loguru's autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **Each `pytest.raises`** becomes `raises` of the form, with the same type and `match=`.

## click, `tests/click/`

The four cases, their inputs and both checks are kept. The port differs from the original in these places:

1. `result = option.get_help_record(context)[1]` moves above the first assert. Rule: "The act ends at the first check, and only checks follow it."
2. `@pytest.mark.parametrize` becomes four module-level cases, `closed`, `open_ends`, `min_only` and `max_only`, in place of pytest's generated ids. Rule: "A case is `name = case(test, input=…, …)` at module level, named by its variable. Each input is named."
3. `import pytest` is gone, and `from cases import case` is added. Rule: "A tester imports `case`, … from `cases.py`, … and only what a test needs."
4. The inputs get annotations, `type: click.IntRange, expect: str`, and the test gets `-> None`. No rule forces this. With them, the type checkers and the runner check each input's type ("the runner checks each input's type when it can read the annotation").
5. The `get_help_record` result goes through `typing.cast(tuple[str, str], …)`. No rule forces this. click types the method as `tuple[str, str] | None`, so pyright and ty both reported the `[1]` subscript (`reportOptionalSubscript`, `not-subscriptable`). A `None` still raises at the subscript, as in the original.

What I ran: `run.py tests` gave 4 passed and 8 checks held. `uvx pyright -p .` gave 0 errors, and `uvx ty check` gave "All checks passed!". I did not run a mutant to see a check fail.
