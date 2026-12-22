> Partly corrected by [spec correction 5](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7096543745): its three rounds of cost do not support "within the spread"; ten rounds give a median 0.41 ms, about 5%, higher with the check.

## Spec correction 4

Post pass 3 of pull request 1188, at `e5d5e7b1`, found these lines of [the spec](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7087813195) and of its corrections false or loose.

**"CPython 3.14.7" is the free-threaded build.** Each probe of the spec and of corrections 1, 2 and 3 that names CPython 3.14.7 ran `mise exec python@3.14`, which is the only 3.14 that mise holds here:

```
$ mise exec python@3.14 -- python -I -c 'import sys, sysconfig; print(sys.version); print(sysconfig.get_config_var("Py_GIL_DISABLED"))'
3.14.7 free-threading build (main, Sep 24 2026, 17:58:28) [Clang 22.1.3 ]
1
```

So each "3.14.7" is 3.14.7t. The spec's disclosure "3.13 and 3.14t are not run" has the two builds of 3.14 the wrong way round. The probe below runs each row on four builds.

**Each CPython row, on four builds.** `compile(source, "m", "exec")`, run as `python -I` on CPython 3.12.14 (mise), 3.13.13 (uv), 3.14.4 (uv, with the GIL) and 3.14.7t (mise, free-threaded). The four give the same result in each row but the last.

```
 row                                  result
 ───────────────────────────────────  ────────────────────────────────────────────────────────────────────────────
 y = ( ×200                           compiles
 y = ( ×201, and [ ×201, and { ×201   SyntaxError: too many nested parentheses, 1:205 to 1:205
 f"{ then ( ×199                      compiles
 f"{ then ( ×200                      SyntaxError: too many nested parentheses, 1:207 to 1:207
 a tuple target 50,000 deep, in a def SyntaxError: too many nested parentheses, 2:205 to 2:205
 a line that quotes ( ×300, then      SyntaxError: too many nested parentheses, 2:205 to 2:205
   y = ( ×201
 y = - ×50,000 1, then a tuple        MemoryError: Parser stack overflowed - Python source too complex to parse
   target 50,000 deep
 format specs 3 deep                  compiles
 format specs 4 deep                  SyntaxError: f-string: expressions nested too deeply, 1:15 to 1:15
 x = 1) before y = ( ×201             SyntaxError: unmatched ')', 1:6 to 1:6
 s = "abc before y = ( ×201           SyntaxError: unterminated string literal (detected at line 1), 1:5 to 1:5
 a dedent that matches no level,      IndentationError: unindent does not match any outer indentation level, 3:10
   before y = ( ×201
 x = (1] before y = ( ×201            SyntaxError: closing parenthesis ']' does not match opening parenthesis '(',
                                        1:7 to 1:7
 x = y[0] ×20,000                     3.12.14 and 3.13.13: RecursionError: maximum recursion depth exceeded during
                                        compilation. 3.14.4 and 3.14.7t: compiles
```

**The cost of the extra lex.** A test in `crates/parsing/tests/` timed `parse_source` on `typing.py` of CPython 3.12.14, joined 9 times (1,069,533 bytes), the best of 30 runs, with `cargo test --release` on `e5d5e7b1`. "No check" is the mutant `return Some(lexer.current_range());` → `return None;`. Three rounds, in turn:

```
 round   with the check   no check
 ─────   ──────────────   ────────
 1       9.32 ms          8.60 ms
 2       9.03 ms          9.18 ms
 3       14.79 ms         9.23 ms
```

The difference is within the spread of the rounds, on one Linux machine with 22 cores.

**The spec.**

- "Only a target that nests through brackets crashes." It holds for the shapes 50,000 deep of its table. At 200,000, a chain of unary operators crashes as a target ([#1192](https://github.com/kalonji-tools/purba/issues/1192)) and as a subscripted value ([#1195](https://github.com/kalonji-tools/purba/issues/1195)).
- "Those commits changed `crates/parsing/src/lib.rs`, but not `parse_source`." `git diff 0029170f f546586b -- crates/parsing/src/lib.rs` has hunks at old L16, L25, L515, L568, L651, L690 and L784. `parse_source` spans L461-L491 at `0029170f`, so no hunk touches it.
- The diagram says ruff marks the target "with a recursion that does not grow the stack → SIGSEGV". That `set_expr_ctx` is the frame that overflows is a reading of the code, and unmeasured.

**Spec correction 3.**

- "The person weighed three answers on 2026-11-22, before the spec." It is unmeasured: it happened in a chat session, which no probe reaches.
- Its L30 and L42 are at `f546586b`.

