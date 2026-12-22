## Spec correction 5

Post pass 4 of pull request 1188, at `f704ae72`, found a shape that the spec and its corrections missed, and a claim of cost that the data of [spec correction 4](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7095967261) does not support.

**A t-string that nests 200 brackets.** CPython 3.12 and 3.13 have no t-string. Their tokenizer reads `t` as a name, so it counts no bracket inside the string. ruff's lexer counts them.

`compile(source, "m", "exec")`, run as `python -I`, with `x = t"{` + `(` × n + `1` + `)` × n + `}"`:

```
 n     3.12.14 and 3.13.13         3.14.4 and 3.14.7t
 ───   ─────────────────────────   ───────────────────────────────────────
 199   invalid syntax, 1:6         compiles
 200   invalid syntax, 1:6         too many nested parentheses, 1:207
```

purba, on a wheel built from `514be021` with `mise run build`, on CPython 3.12.14, with `def test_one(): assert 1 == 1` after the line. `514be021` counts the brackets as `f704ae72` does:

```
$ purba test_t199.py
test_t199.py project error: SyntaxError: invalid syntax (test_t199.py, line 1)
test_t199.py::test_one blocked: test_t199.py did not load
1 case: 1 blocked; 1 project error
exit 4

$ purba test_t200.py
test_t200.py project error: SyntaxError: too many nested parentheses
0 cases; 1 project error
exit 4
```

So on 3.12 and 3.13, purba refuses that module in the words of the bracket, and CPython refuses it as invalid syntax. CPython loads neither module.

**The cost of the extra lex.** Correction 4 said the difference "is within the spread of the rounds". Two of its three times with the check fall outside the range of the times without it. Ten rounds, in turn, with the same probe on `f704ae72` (best of 30 parses of `typing.py` of CPython 3.12.14 joined 9 times, 1,069,533 bytes, `cargo test --release`; "no check" is `return Some(lexer.current_range());` → `return None;`):

```
 round   with the check   no check
 ─────   ──────────────   ────────
 1       10.11 ms         16.55 ms
 2       8.87 ms          10.69 ms
 3       9.11 ms          8.80 ms
 4       8.73 ms          8.98 ms
 5       9.36 ms          8.81 ms
 6       9.35 ms          8.74 ms
 7       9.41 ms          8.91 ms
 8       8.94 ms          8.88 ms
 9       10.89 ms         9.28 ms
 10      9.37 ms          10.45 ms
 ─────   ──────────────   ────────
 median  9.36 ms          8.95 ms
```

The medians differ by 0.41 ms, about 5%, and the two ranges overlap. One Linux machine with 22 cores.

**Spec correction 3.** "Two said that" counts the Decision Outcomes. The Context of `cpython-alone-refuses-a-module-that-its-compiler-refuses.md` also held it, in a row frozen at its own commit ([L13 at `f546586b`](https://github.com/kalonji-tools/purba/blob/f546586b/docs/decisions/cpython-alone-refuses-a-module-that-its-compiler-refuses.md?plain=1#L13)).
