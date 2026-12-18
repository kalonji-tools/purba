# Notes on the port

The port keeps every input and expected value. All 21 cases pass (`OUTPUT.txt`).

## Where the port differs, and why

- **conftest.py:** the form has no conftest, so each test file holds its fixtures. loguru's autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case. click's `runner` becomes a function that the test takes as `runner: CliRunner = use(runner)`.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **Each `pytest.raises`** becomes a `try` of one path that keeps the message, and a check of it: `startswith`, `==` or `in`, as the original's pattern reads. The original `test_invalid_format` checks the type alone; the port checks the message too. `format: object` passes a wrong type on purpose.
- **`pytest.warns`** becomes `warnings.catch_warnings(record=True)`, a check that a warning came, and a check that the first one holds the original's pattern. click gives the warning twice.
