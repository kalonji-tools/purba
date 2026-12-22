## Control of `a9450782`

Plan step 4: parsing runs ruff's `SemanticSyntaxChecker`, and refuses the first error that it reports. All three tests then fail.

### The change

On a clone at `a9450782`, `crates/parsing/src/lib.rs`:

```diff
diff --git a/crates/parsing/src/lib.rs b/crates/parsing/src/lib.rs
index fca3be3a..427c9db4 100644
--- a/crates/parsing/src/lib.rs
+++ b/crates/parsing/src/lib.rs
@@ -25,6 +25,8 @@ use ruff_python_ast::{
 use ruff_source_file::LineIndex;
 use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};
 
+mod control;
+
 const BYTE_ORDER_MARK: char = '\u{feff}';
 
 /// One module: its text, ruff's tree of that text, where its trivia is, and
@@ -428,7 +430,8 @@ pub fn parse_source(mut source: String) -> Result<Module, Error> {
     let first = parsed
         .errors()
         .first()
-        .map(|error| (error.error.to_string(), error.location));
+        .map(|error| (error.error.to_string(), error.location))
+        .or_else(|| control::first(parsed.syntax(), &source));
     let trivia = trivia(&source, parsed.tokens());
     let lines = LineIndex::from_source_text(&source);
     let module = Module {
```

`crates/parsing/src/control.rs` holds the scope model of [the probe](https://github.com/kalonji-tools/purba/issues/1131#issuecomment-7062896989), with the target 3.14. It is never committed.

### The commands and their output

CPython 3.12.14, from `mise exec`. The wheel is built by `maturin build` from the clone.

```
$ cargo test -p purba-parsing --test parse -- a_module_that_cpythons
test a_module_that_cpythons_compiler_refuses_parses ... FAILED
thread 'a_module_that_cpythons_compiler_refuses_parses' (3060983) panicked at crates/parsing/tests/parse.rs:539:13:
test_return_module.py: the CPython that loads the module refuses it, not parsing: Syntax(SyntaxError { message: "`return` statement outside of a function", start: Position { line: 1, column: 1 }, end: Position { line: 1, column: 9 } })
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.00s
$ PATH="$PWD/target/wheel-venv/bin:$PATH" bats --print-output-on-failure -f "compiler refuses" tests/skeleton.bats
1..2
not ok 1 a module CPython's compiler refuses prints CPython's error once, and its test as blocked
# (in test file tests/skeleton.bats, line 517)
#   `diff -u - <(printf '%s\n' "${output}") <<'LINES'' failed
# --- -	2026-11-21 14:27:50.477092555 +0100
# +++ /dev/fd/63	2026-11-21 14:27:50.474473862 +0100
# @@ -1,3 +1,2 @@
# -test_return.py project error: SyntaxError: 'return' outside function (test_return.py, line 1)
# -test_return.py::test_one blocked: test_return.py did not load
# -1 case: 1 blocked; 1 project error
# +test_return.py project error: SyntaxError: `return` statement outside of a function
# +0 cases; 1 project error
# Last output:
# test_return.py project error: SyntaxError: `return` statement outside of a function
# 0 cases; 1 project error
not ok 2 a module CPython's compiler refuses, with no test, prints only its count
# (in test file tests/skeleton.bats, line 529)
#   `run -2 --separate-stderr purba test_return_alone.py' failed, expected exit code 2, got 4
# test_return_alone.py project error: SyntaxError: `return` statement outside of a function
# 0 cases; 1 project error
# Last output:
# test_return_alone.py project error: SyntaxError: `return` statement outside of a function
# 0 cases; 1 project error
```

The Rust test stops at its first refused module, so this run names only `test_return_module.py`. Of the test's 47 modules, the probe's checker refuses 42 on 3.14. The 5 that it passes are `except:` before `except E:`, `break` in `except*`, `case f'x'`, `f(__debug__=1)` and `x = f"{*a}"`, so no control of this kind fails on them.

Assisted-by: Claude:claude-opus-5-5
