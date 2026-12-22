## Probe, against `main` at `98de3a97` and ruff's parser `=0.0.17`

**1. ruff with a target version, against CPython.**
A Rust program called `parse_unchecked` with `ParseOptions::from(PySourceType::Python).with_target_version(v)`, for `v` = 3.12, 3.13 and 3.14.
It ran each form of [the research's section 3.1](https://github.com/kalonji-tools/purba/blob/25249e34f65d058e3f04eb5073479f82a8c10f1a/research/parsing-ruff-and-cpython.md?plain=1#L250-L269): `def f[T = int]()`, `type A[T = int]`, `class C[T = int]`, `except A, B:`, `except* A, B:`, `t'{1}'`, `lazy import os`, `[*a for a in b]`, `{**a for a in b}`, `(*a for a in b)`, `case +1:` and `f((a)=1)`.

- `errors()` was empty for each form, on each target.
- `unsupported_syntax_errors()` held one entry exactly where the research says that CPython refuses the form. On 36 pairs of a form and a version, 0 differ.
- Its words name the version, for example `Cannot use t-strings on Python 3.12 (syntax was added in Python 3.14)`.
- ruff 0.0.17 knows [21 kinds](https://github.com/astral-sh/ruff/blob/0.17.0/crates/ruff_python_parser/src/error.rs#L1094-L1141). On 3.12 and later, only the 7 kinds above can fire.

**2. The tester's lines on the wheel of `98de3a97`.**

```
$ cat test_tstring.py
y = t"x"
def test_one():
    assert 1 == 1
```

| Python | purba prints | exit |
|---|---|---|
| 3.12.15 | `test_tstring.py project error: SyntaxError: invalid syntax (test_tstring.py, line 1)`, `test_tstring.py::test_one blocked: test_tstring.py did not load`, `1 case: 1 blocked; 1 project error` | 4 |
| 3.13.13 | the same | 4 |
| 3.14.4 | `test_tstring.py::test_one passed`, `1 case: 1 passed` | 0 |

`def f[T = int](): pass` gives `SyntaxError: expected '(' (test_default.py, line 1)` on 3.12, exit 4, and passes on 3.13 and 3.14.

`lazy import os` gives the same three lines on 3.12, 3.13 and 3.14, with `SyntaxError: invalid syntax (test_lazy.py, line 1)`, exit 4.
`compile()` on 3.14.10t gives `SyntaxError: invalid syntax` for it.
The abi3 wheel does not install on 3.14t, so that row is CPython's alone.

Assisted-by: Claude:claude-opus-5-5
