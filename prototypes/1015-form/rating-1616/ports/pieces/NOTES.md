# Notes on the port

The port keeps every input and expected value. All 21 cases pass (`OUTPUT.txt`).

## Where the port differs, and why

- **conftest.py:** the form has no conftest, so each test file holds its fixtures. loguru's autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case. click's `runner` becomes a function that the test takes as `runner: CliRunner = use(runner)`.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **Each `pytest.raises` and `pytest.warns`** becomes `raises` or `warns` of the form, with the same type and `match=`.
