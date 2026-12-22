## Task

**Report a module whose subscripted value chains too many unary operators, and do not crash.**
File: `crates/parsing/src/lib.rs`, `parse_source`.

**Done when** `purba` runs the module of the row `y = (-×200,000 x)[0]` below, prints a line that says why, and exits with one of purba's own codes.

## The claim that is false

[`docs/decisions/purba-parses-python-with-ruff.md` L54-L57](https://github.com/kalonji-tools/purba/blob/f546586b/docs/decisions/purba-parses-python-with-ruff.md?plain=1#L54-L57) says:

> `[workspace.dependencies]` turns on the feature `stacker` of `ruff_python_parser`.
> With it, ruff's parser grows the stack when a module nests deep.

## What it actually does

Before it parses a subscript, ruff marks the value with `set_expr_ctx(&mut value, ExprContext::Load)` ([`parser/expression.rs` L889-L891 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/expression.rs#L889-L891)).
`set_expr_ctx` calls itself once for each unary operand, and does not grow the stack ([`parser/helpers.rs` L10-L31 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/helpers.rs#L10-L31)).
That `set_expr_ctx` is the frame that overflows is a reading of the code, and unmeasured.

Each module is `def test_deep():`, then the line below, then `    assert 1 == 1`. Wheels built with `mise run build`, Linux, CPython 3.12.14. CPython is `compile(source, path, "exec")` on CPython 3.14.7t.

```
 line                                purba, main f546586b       purba, 514be021 (pull request 1188)   CPython 3.14.7t
 ──────────────────────────────────  ─────────────────────────  ────────────────────────────────────  ──────────────────────────────
 y = (-×20,000 x)[0]                 exit 4, CPython's          exit 4, CPython's MemoryError         MemoryError: Parser stack
                                     MemoryError                                                      overflowed - Python source
                                                                                                      too complex to parse
 y = (-×200,000 x)[0]                nothing, exit 139          nothing, exit 139                     the same MemoryError
 y = -×200,000 x                     exit 4, CPython's          exit 4, CPython's MemoryError         the same MemoryError
                                     MemoryError
```

139 is 128 + 11 (SIGSEGV).
No bracket nests here, so the refusal that pull request 1188 adds does not reach these modules.
CPython refuses each of them, so a refusal by purba refuses no module that CPython loads.

[An assignment target that chains unary operators deep crashes purba with no output](https://github.com/kalonji-tools/purba/issues/1192) reaches the same recursion through an assignment target.

## Where it came from

Post pass 3 of pull request 1188, on 2026-11-23.

Assisted-by: Claude:claude-opus-5-5

