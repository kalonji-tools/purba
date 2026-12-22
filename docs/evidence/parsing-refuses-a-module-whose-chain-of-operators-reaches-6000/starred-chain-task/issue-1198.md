## Task

**Report a module whose assignment target chains too many starred values, and do not crash.**
File: `crates/parsing/src/lib.rs`, `parse_source`.

**Done when** `purba` runs the module of the row `"* " × 50,000 + "x = 1"` below, prints a line that says why, and exits with one of purba's own codes.

## What it actually does

ruff marks an assignment target with `set_expr_ctx`, which calls itself once for each starred value, and does not grow the stack ([`parser/helpers.rs` L15-L18 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/helpers.rs#L15-L18)).
That `set_expr_ctx` is the frame that overflows is a reading of the code, and unmeasured.

Each module is `def test_deep():`, then a line of the target, then `    assert 1 == 1`. Wheel built with `mise run build` from `781867ec`, Linux, CPython 3.12.14. CPython is `compile(source, path, "exec")`.

```
 target line                 purba, main 781867ec                          CPython 3.12.14, 3.13.13, 3.14.4, 3.14.10t
 ──────────────────────────  ────────────────────────────────────────────  ──────────────────────────────────────────
 "* " × 20,000 + "x = 1"     exit 4, Starred expression cannot be used     SyntaxError: invalid syntax 2:7
                             here
 "* " × 50,000 + "x = 1"     nothing, exit 139                             SyntaxError: invalid syntax 2:7
 "* " × 200,000 + "x = 1"    nothing, exit 139                             SyntaxError: invalid syntax 2:7
 "*-" × 100,000 + "x = 1"    nothing, exit 139                             SyntaxError: invalid syntax 2:7
```

139 is 128 + 11 (SIGSEGV).
CPython refuses each of them at the second `*`, so a refusal by purba refuses no module that CPython loads.

[An assignment target that chains unary operators deep crashes purba with no output](https://github.com/kalonji-tools/purba/issues/1192) reaches the same recursion through a unary operand.

## Where it came from

The probe for the spec of [#1192](https://github.com/kalonji-tools/purba/issues/1192), on 2026-11-23.

Assisted-by: Claude:claude-opus-5-5
