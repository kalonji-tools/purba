# Port notes

## Where the port differs, and why

- **Setup → a reset call at the module's top** (the reset rule). loguru: the conftest's autouse `reset_logger` body sits in the test module, then `reset_logger()` runs. freezegun: `setup_function` became `freezegun.config.reset_config()`.
- **Teardown dropped**: "Nothing runs after a case".
- **`writer`** is the conftest fixture, copied as is. Each case of a parametrized test names `writer=use(writer)`: "a test with cases has no default".
- **Each parametrize item is a named case**: 20 + 5 = 25.
- **`test_invalid_format`** gained `match=r"^Invalid format, it should be a string or a function, not: "` ("not checked by its type alone"). It checks more than the original.
- **`assert_called_once_with(...)`** became `call_count == 1`, `call_args.args == ()` and `call_args.kwargs == {…}`. A mock's assert method is a call in the act; alone, it gives `no check ran`.
- **`test_extend_default_ignore_list`** takes a new input, `expected_ignore_list`, a literal in each case: `[…] + ignorelist` was refused as computed.

## Rules missing, wrong or unclear

1. **The runner contradicts FORM.md.** Line 208 refuses any decorator but `@skip`/`@skip_if`, and line 4 omits `before`. Yet a probe with `@before(freezegun.config.reset_config)` ran: `✓ test_before_decorator › …`.
2. **"At the top" is not enforced.** A probe with the reset as the module's last line passed. The rule does not say if the reset's `def` may sit in the test module (mine does).
3. **All modules of a run share one parent.** A probe's module-top `configure(extend_ignore_list=["leak"])` in `test_a.py` reached `test_b.py`: `reading 'leak' (str)`. FORM.md says only "imports a module once".
4. **An operator on an input** is not covered. The refusal reads `the expected value computes `ignorelist`; an expected value is a literal, or operators on literals`: it blames the input, which line 29 allows.
5. **Mock assert methods** are not covered. A failing `assert_called_once_with` is a failure (`the act raised AssertionError`), not a refusal, though line 58's reason holds for it.

## What surprised me

- `mock.patch("freezegun.api._freeze_time.__init__")` was live at the first check, with no `⚠ the act replaced …`: the watch reads module attributes only, and skips `_` names.
- A long check is cut (`call_args.kwargs == {'time_to_freeze…`): a pass hides its expected value.
- pyright: 9 errors, 2 warnings; ty: 9 diagnostics. Each error is in the conftest code copied as is (function attributes, `loguru._logger`); pyright's warnings are on the original `1 / 0`. The freezegun file is clean.
