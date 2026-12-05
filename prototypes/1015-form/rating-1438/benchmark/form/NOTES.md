# Notes on the port

## Where the port differs, and why

- **`reset_logger`** is `@before(reset_logger)` on each loguru test. No reset after: "nothing runs after a case".
- **`writer`** is a class, `use(Writer)`, for the type checkers.
- **`test_invalid_format`** gets `match=r"^Invalid format, it should be a string or a function, not: "`. Rule: "not checked by its type alone". A new check. Its input is `object` ("a wrong type on purpose").
- **`eq_(a, b)`** is a plain `assert`. Rule: "an assert inside a reading is refused".
- **`== NO_VALUE`** is `isinstance(…, NoValue)`. `NoValue` has one member: the same check. Rule: "a computed expected value is refused".
- **Each class** is now 2 cases, with `config_args` as an input. `DBMBackendTest` keeps `if has_fcntl:`. `setup_class` is gone: it checked nothing.
- **The shared file** is the stock `DbmFile` (`Checkpoints` + `Fingerprints`). Fingerprint: the dbm contents, or `None` with no file.
  - It is now in `tempfile.gettempdir()`, read at import, not in the working directory. The run's folder is watched, and each case's temp dir is removed.
  - `restore` does the jobs of `teardown_method` and the module's `teardown()`. With no file at the checkpoint, it deletes each `test_fname*` file; else it writes back the contents. Nothing runs at a run's end.

## Rules missing, wrong or unclear

1. **Missing: where a stock's file lives.** The rules name "a database file", but the run's folder and the case's temp dir both rule it out.
2. **Missing: a stock outlives the run.** With `restore` a no-op, the runner printed `blocked: the stock DbmFile is dirty since dbm_set_get_value … left it changed`. The next run took the leftover file as its checkpoint, unblocked.
3. **Unclear: a sentinel.** The runner printed `the expected value computes `NO_VALUE``, but a name computes nothing.
4. **Missing: an `object` input breaks the type checkers.** pyright: `Argument of type "object" cannot be assigned to parameter "format"`. ty: `no-matching-overload`.
5. **Unclear: `raises` is a check.** `test_invalid_format` has no assert, and it printed `✓ … › raises`. The rules do not say this.
6. **Wrong: the count line.** The runner prints `skipped` only when the count is not 0. FORM.md always shows it.

## Surprises

The runner was silent on an annotation it cannot read (`Record`, for type checkers only). pyright's 6 errors come from the original code (loguru internals, `_backend_loader`) and from the `object` input.
