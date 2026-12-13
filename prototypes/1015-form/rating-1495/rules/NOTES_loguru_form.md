# Notes on the port

## loguru, `tests/test_add_option_format.py`

### Where the port differs, and why

- **`reset_logger`** is `@before(reset_logger)` on each loguru test. No reset after: "nothing runs after a case".
- **`writer`** is a class, `use(Writer)`, for the type checkers.
- **`test_invalid_format`** gets `match=r"^Invalid format, it should be a string or a function, not: "`. Rule: "not checked by its type alone". A new check. Its input is `object` ("a wrong type on purpose").

### Rules missing, wrong or unclear

1. **Missing: an `object` input breaks the type checkers.** pyright: `Argument of type "object" cannot be assigned to parameter "format"`. ty: `no-matching-overload`.
2. **Unclear: `raises` is a check.** `test_invalid_format` has no assert, and it printed `✓ … › raises`. The rules do not say this.
3. **Wrong: the count line.** The runner prints `skipped` only when the count is not 0. FORM.md always shows it.

### Surprises

The runner was silent on an annotation it cannot read (`Record`, for type checkers only).
