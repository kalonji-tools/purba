# Notes on the ports

## loguru, `tests/loguru/`

The port keeps every input and expected value.

### Where the port differs, and why

- **conftest.py:** the form has no conftest, so each test file holds its fixtures. The autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **`writer` with no annotation:** see finding 1.

### Rules missing, wrong or unclear

1. **The input type check fails on `Any`.** With `writer: Any = use(writer)`, each case gave `✗ … › runner … TypeError: typing.Any cannot be used with isinstance()`. That counts as failed (the code's fault), but the fault is the runner's. On a case-given input, the same annotation passed.
2. **Does `raises` alone count as a check?** "A check is one comparison", and a case with no check is refused. But `test_invalid_markups` has only a `raises`, and it passes.
3. **Where do shared fixtures live?** No rule says.
4. **An input declared `object`** type-checks on the case line. But the act's call then fails both checkers (pyright `reportArgumentType`, ty `no-matching-overload`).

## freezegun, `tests/freezegun/`

### Where the port differs, and why

1. `setup_function` → `@before(freezegun.config.reset_config)` on each test ("Use it to reset global state"). `teardown_function` is dropped ("nothing runs after a case").
2. `parametrize` → one named case for each parameter set ("A case is `name = case(test, input=…)`"). There are 5 cases, as pytest has 5 items.
3. `assert_called_once_with(**kw)` → 3 checks: `call_count == 1`, `call_args.args == ()`, `call_args.kwargs == {…}` ("A check is one comparison"; "any other call" is refused). The values do not change.
4. `[…12 defaults] + ignorelist` is refused. A new input, `expected_ignore_list`, holds the full list in each case ("A computed expected value is refused … take it as an input"). The run showed:
   `line 48: the expected value computes `ignorelist`; an expected value is a literal, or operators on literals …`

### Rules missing, wrong or unclear

- **Unclear: an operator on an input.** The rule lists "a literal, operators on literals, an input, or a list … of these". `{"ignore": ignorelist}` passes, but `[…] + ignorelist` is refused. The text does not say if an operator can join a literal and an input. So the 12 defaults are written twice.
- **Missing: mock's assert methods.** "An `assert` that runs in the act is refused" covers only `assert` statements.
  - `init.assert_called_once_with(**KW)` before `assert init.call_count == 1` **passed**. The real check was hidden in the act, with no `✓` line.
  - Alone, the call was refused: `no check ran`.
  - When it failed: `✗ … act … the act raised AssertionError`, a failure, not a refusal.
- **Gap: a patched class attribute is not reported.** A patch of `freezegun.config.Settings.__init__` printed no `⚠`; a patched module attribute printed `⚠ the act replaced freezegun.config.settings`. This agrees with the text, but a reviewer does not see the most frequent `mock.patch`, as in my port.

### What surprised me

- A check's label cuts the expected dict to `{'time_to_freeze…`, so all kwargs checks look the same. On a failure, `why` names only the first difference (`['tz_offset']: an int is not a float`), not the second.
- `call_args_list == [((), {…})]` was compared item by item, with mock's `_Call` as a tuple. That one check could replace `assert_called_once_with`. I kept 3 checks because they are easier to read.
- All checker diagnostics (pyright 11, ty 10) are in the loguru port; mine has none.
