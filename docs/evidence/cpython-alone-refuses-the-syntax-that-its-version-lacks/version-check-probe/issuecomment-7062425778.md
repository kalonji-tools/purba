## Probe: ruff's version check against CPython, and the tester's lines

This probe shows what [the probe on the issue](https://github.com/kalonji-tools/purba/issues/1130#issuecomment-7061770130) described without its program, its command or its output.

### 1. ruff's `unsupported_syntax_errors()` against CPython's `compile()`

A crate that depends on `ruff_python_parser = "=0.0.17"` and `ruff_python_ast = "=0.0.17"`, the pins of `Cargo.toml` at `98de3a97`. Its `src/main.rs`:

```rust
//! For each form and each target, prints whether ruff lists the form as
//! syntax that the target lacks: `form<TAB>target<TAB>refuses|runs`.
use ruff_python_ast::{PySourceType, PythonVersion};
use ruff_python_parser::{parse_unchecked, ParseOptions};

pub const FORMS: &[(&str, &str)] = &[
    ("type-param-default", "def f[T = int](): pass\n"),
    ("type-alias-default", "type A[T = int] = list[T]\n"),
    ("class-default", "class C[T = int]: pass\n"),
    ("except-comma", "try:\n    pass\nexcept ValueError, TypeError:\n    pass\n"),
    ("except-star-comma", "try:\n    pass\nexcept* ValueError, TypeError:\n    pass\n"),
    ("t-string", "x = t'{1}'\n"),
    ("lazy-import", "lazy import os\n"),
    ("unpack-in-list", "x = [*a for a in b]\n"),
    ("unpack-in-dict", "x = {**a for a in b}\n"),
    ("unpack-in-generator", "x = (*a for a in b)\n"),
    ("case-plus", "match x:\n    case +1:\n        pass\n"),
    ("paren-keyword", "f((a)=1)\n"),
];

fn main() {
    for v in [PythonVersion::PY312, PythonVersion::PY313, PythonVersion::PY314] {
        for (name, src) in FORMS {
            let parsed = parse_unchecked(src, ParseOptions::from(PySourceType::Python).with_target_version(v));
            assert!(parsed.errors().is_empty(), "{name}: ruff's errors() is empty");
            let verdict = if parsed.unsupported_syntax_errors().is_empty() { "runs" } else { "refuses" };
            println!("{name}\t{v}\t{verdict}");
        }
    }
}
```

`cpython.py`, run with each Python's `-I`, compiles the same forms, read from `main.rs`:

```python
"""Compiles each form of main.rs's FORMS, and prints its verdict on this CPython."""
import re
import sys

text = open(sys.argv[1]).read()
version = f"{sys.version_info.major}.{sys.version_info.minor}"
for name, source in re.findall(r'\("([a-z-]+)", "((?:[^"\\]|\\.)*)"\)', text):
    source = source.encode().decode("unicode_escape")
    try:
        compile(source, name, "exec")
        verdict = "runs"
    except SyntaxError:
        verdict = "refuses"
    print(f"{name}\t{version}\t{verdict}")
```

The commands, and the join of the two outputs:

```
$ cargo run -q --offline > ruff.tsv          # exit 0
$ for v in 3.12 3.13 3.14; do "v$v/bin/python" -I cpython.py src/main.rs; done > cpython.tsv
$ join -t$'\t' <(awk -F'\t' '{print $1"@"$2"\t"$3}' ruff.tsv | sort) \
               <(awk -F'\t' '{print $1"@"$2"\t"$3}' cpython.tsv | sort) > joined.tsv
$ echo "pairs=$(wc -l < joined.tsv) differ=$(awk -F'\t' '$2!=$3' joined.tsv | wc -l)"
pairs=36 differ=0
```

The Pythons are 3.12.15, 3.13.13 and 3.14.4. Each row of `joined.tsv` is `form@version`, ruff's verdict, then CPython's:

```
case-plus@3.12	refuses	refuses
case-plus@3.13	refuses	refuses
case-plus@3.14	refuses	refuses
class-default@3.12	refuses	refuses
class-default@3.13	runs	runs
class-default@3.14	runs	runs
except-comma@3.12	refuses	refuses
except-comma@3.13	refuses	refuses
except-comma@3.14	runs	runs
except-star-comma@3.12	refuses	refuses
except-star-comma@3.13	refuses	refuses
except-star-comma@3.14	runs	runs
lazy-import@3.12	refuses	refuses
lazy-import@3.13	refuses	refuses
lazy-import@3.14	refuses	refuses
paren-keyword@3.12	refuses	refuses
paren-keyword@3.13	refuses	refuses
paren-keyword@3.14	refuses	refuses
t-string@3.12	refuses	refuses
t-string@3.13	refuses	refuses
t-string@3.14	runs	runs
type-alias-default@3.12	refuses	refuses
type-alias-default@3.13	runs	runs
type-alias-default@3.14	runs	runs
type-param-default@3.12	refuses	refuses
type-param-default@3.13	runs	runs
type-param-default@3.14	runs	runs
unpack-in-dict@3.12	refuses	refuses
unpack-in-dict@3.13	refuses	refuses
unpack-in-dict@3.14	refuses	refuses
unpack-in-generator@3.12	refuses	refuses
unpack-in-generator@3.13	refuses	refuses
unpack-in-generator@3.14	refuses	refuses
unpack-in-list@3.12	refuses	refuses
unpack-in-list@3.13	refuses	refuses
unpack-in-list@3.14	refuses	refuses
```

The `assert` in `main.rs` held on each pair, so `errors()` was empty each time.

### 2. The tester's lines on the wheel of `98de3a97`

The wheel is `mise run build` at `98de3a97`, installed with `uv pip install` in one venv for each Python. `test_tstring.py` holds:

```python
y = t"x"
def test_one():
    assert 1 == 1
```

```
$ v3.12/bin/python -V; v3.12/bin/purba test_tstring.py; echo "exit $?"
Python 3.12.15
test_tstring.py project error: SyntaxError: invalid syntax (test_tstring.py, line 1)
test_tstring.py::test_one blocked: test_tstring.py did not load
1 case: 1 blocked; 1 project error
exit 4
$ v3.13/bin/python -V; v3.13/bin/purba test_tstring.py; echo "exit $?"
Python 3.13.13
test_tstring.py project error: SyntaxError: invalid syntax (test_tstring.py, line 1)
test_tstring.py::test_one blocked: test_tstring.py did not load
1 case: 1 blocked; 1 project error
exit 4
$ v3.14/bin/python -V; v3.14/bin/purba test_tstring.py; echo "exit $?"
Python 3.14.4
test_tstring.py::test_one passed
1 case: 1 passed
exit 0
```

Assisted-by: Claude:claude-opus-5-5
