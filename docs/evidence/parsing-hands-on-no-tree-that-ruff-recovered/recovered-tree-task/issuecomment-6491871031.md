## Measured on `main` at `b82e8b6`, and decided before the spec

The wheel built from `main` at `b82e8b6` ran each module below. The column "ruff flags it" is `Module::has_syntax_error()`.

| module | ruff flags it | purba prints | exit |
|---|---|---|---|
| `def test_bad1(:` among three other tests | yes, with two errors at line 4 | `test_ok error: SyntaxError: invalid syntax (…, line 4)`, then `did not load` for each other test | 4 |
| `x = (` on the last line, line 7 | yes: `unexpected EOF while parsing` at line 8 | `SyntaxError: '(' was never closed (…, line 7)` | 4 |
| `return 5` at module level | no | `SyntaxError: 'return' outside function (…, line 4)` | 4 |
| `nonlocal q` with no binding | no | `SyntaxError: no binding for nonlocal 'q' found (…, line 5)` | 4 |
| `x = (`, and no test | yes | `0 tests: 0 passed, 0 failed, 0 raised, 0 unknown, 0 errors` | 2 |
| `def helper(:`, and no test | yes | the same `0 tests` line | 2 |

- **The last two rows are a defect.** The error of a module that does not parse never shows when selection hands on no test. [An error stops only the work that depends on it](https://github.com/kalonji-tools/purba/blob/b82e8b6/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md?plain=1#L42) says that it shows. [`modules`](https://github.com/kalonji-tools/purba/blob/b82e8b6/crates/command/src/lib.rs#L89-L91) skips a module with no test to hand on, and did so before [Selection takes an async test, a generator test and a test with an unfilled parameter as tests it can call](https://github.com/kalonji-tools/purba/issues/670) merged.
- **ruff does not flag every syntax error that CPython refuses.** A `return` outside a function and a `nonlocal` with no binding pass ruff's parser. CPython names each when load compiles the module, so load keeps a path for a syntax error.
- **ruff's words are not CPython's.** One mistake can give two ruff errors, and ruff can name a different line.

### Decided on 2026-10-29

The person chose each of these:

- **Parsing refuses a module with a syntax error, in ruff's words.** `parse` gives an error in place of a `Module`, so no later part holds a tree that ruff recovered. That answers [Does parsing ever hand a later part a tree that ruff recovered?](https://github.com/kalonji-tools/purba/issues/675) with "never", and the guard in [`rewrite`](https://github.com/kalonji-tools/purba/blob/b82e8b6/crates/assertion/src/lib.rs#L65) goes.
- **[A module that did not load prints its error once for each of its tests](https://github.com/kalonji-tools/purba/issues/681) comes first, and blocks this issue.** It builds the line of an error that belongs to no test, and the count that counts that error once. This issue then prints its errors on that line.
- **The two `0 tests` rows are test cases of this issue.** Its Done when already covers them.

Two shapes were not chosen:

- **Parsing flags the module, and each of its tests prints as stopped.** Selection then names tests from a tree that ruff recovered, such as `test_bad1`.
- **CPython names the error at load, and a module that ruff flags loads though it has no test.** It rewrites "An error shows in the earliest part that can see it" for a syntax error.

Assisted-by: Claude:claude-opus-5-5
