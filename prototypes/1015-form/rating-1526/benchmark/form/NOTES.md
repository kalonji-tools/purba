# Notes on the ports

Each file had its own porter.

## test_add_option_format.py

- **conftest.py:** the form has no conftest, so each test file holds its fixtures. The autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **`writer` with no annotation:** the input type check fails on `Any`. With `writer: Any = use(writer)`, each case gave `✗ … › runner … TypeError: typing.Any cannot be used with isinstance()`. On a case-given input, the same annotation passed.

## test_activation.py

### Where the port differs

- **`test_disable`, `test_enable`:** the input `should_log: bool` became `expected: str`, the literal that the original's `if` picked. Rules: "The act has one path"; "A computed expected value is refused".
- **`test_multiple_activations`:** the original has 13 asserts between its calls. The act collects each count, and one check compares the list. Rule: "The act ends at the first check".
- **`test_invalid_*_name`:** `match=` added ("not checked by its type alone"); the input is declared `object`.
- **Fixtures:** `reset_logger` became `@before(reset_logger)`, without its teardown ("nothing runs after a case"). The two params of `incomplete_frame_context` became two fixtures; each case picks one ("A case may pick another fixture"). `monkeypatch` became an assignment that is never undone.
- **Last line, `__name__ = "tests.test_activation"`:** see finding 1.

### Rules missing, wrong or unclear

1. **Missing: the name a test module runs under.** run.py imports the file as `test_activation`; pytest imports it as `tests.test_activation`, and loguru activates by that name. Without the line, 8 cases failed: `✗ disable_tests › result == expected … reading 'message\n'`.
2. **Wrong: a runner crash counts as a failure.** A probe set `__name__` above its tests. The run printed `✗ one › runner … what KeyError: 'tests.test_named'`. The form says "a failure is the code's", but the fault was the test's. So the line must come after every `def`.
3. **Unclear: a patch in a fixture is never reported.** The same patch in the act gave `⚠ the act replaced loguru._logger.get_frame`; in a fixture, it gave nothing. A reviewer does not see it.
4. **Unclear: the `object` rule moves the type error.** The case lines are clean, but both checkers flag the call inside the test: pyright `Argument of type "object" cannot be assigned to parameter "name"`, ty `invalid-argument-type`.
5. **Unclear: `raises` is a check.** A test with only a `raises` passes (`✓ invalid_enable_int › raises`). The form refuses "a case in which no check ran", but never says that a `raises` counts.
6. **Wrong: the count line.** The form gives `… skipped`. The runner printed `33 cases: 33 passed · 0 failed · 0 refused · 0 blocked   (33 checks held)`: no skipped count, and an unnamed checks count.

### Type checkers

Each checker gives 15 diagnostics for this file, none on a case line: code copied from conftest, the original's `logger._core`, and finding 4.
