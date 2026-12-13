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

## activesoup, tests/test_forms.py

### Where the port differs, and why

- **`localwebserver`** is a stock, `use(LocalWebServers)`: `sample()` starts the server, `discard()` stops it. Rule: a `use(factory)` fixture has no undo ("nothing runs after a case"). Only a stock gets an undo.
- **Each case starts its own server** on port 60123, not one for the session: 1.1 s a case, from conftest's 1 s retry. Rules: "calls each factory once in each case", "each case runs in a forked process of its own".
- **`sample()` stops the server when its start raises,** as conftest adds its finalizer before the start (see 2).
- **`fingerprint()`** reads the server's pid and exit code. Rule: a stock offers `Fingerprints` or `Checkpoints`. The server keeps no state between requests.
- **`pytest.fail` is `RuntimeError`.** The liveness check moves before the `try`, or `except Exception` would swallow it. The parts for running the server by hand (`__enter__`, `__exit__`, `serve_forever`, `__main__`) are dropped.
- The five tests are unchanged, and each runs once under its own name.

### Rules missing, wrong or unclear

1. **Missing: how to stop a process that a fixture starts.** FORM.md gives a stock as "a database file"; only `cases.py` says "a server".
2. **Missing: whether `discard` runs after `sample()` raises.** It does not. A probe without the guard, `start_remote(timeout=0)`, printed `building an input raised RuntimeError: Timed out waiting 0 seconds…`, and `discard()` did not stop the server.
3. **Unclear: what a stock with no state fingerprints.** Without `Fingerprints`: `the stock LocalWebServers offers neither Fingerprints nor Checkpoints, so a check that changes it cannot be seen`.
4. **Unclear: whether a stock's code in the test module is watched.** Its `if not self._serverthread.is_alive()` went one way in each case, and nothing was refused. The rule names only code "that the test calls".
5. **Wrong: the count line.** It prints `(26 checks held)`. FORM.md does not show it.

### Surprises

- Each test prints `⚠ line N reads the private name _raw_response`: the original's reading, kept.
- In a failed case's `output`, the case's `print` (Connection refused) came after the server's log, though it ran first.
