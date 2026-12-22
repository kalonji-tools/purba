## Probe: how the cases of the 1015 ports are bound, and how pytest spells a case

Two questions, each run once on Linux 7.3.6, CPython 3.13.13 (GIL build):

1. Does each case of the 1015 ports have one name, at the top of its module?
2. What id does pytest give a case from its inputs?

### 1. The cases of the 1015 ports, at `7d7d4d03`

`count_cases.py` parses each port and each pytest original of `prototypes/1015-form/` at `7d7d4d03`, with no import:

```python
"""Count how each case(...) in the 1015 ports is bound, and how each pytest
original parametrizes. Run with the prototype root as argv[1]."""
import ast
import sys
from pathlib import Path

root = Path(sys.argv[1])


def is_call(node, name):
    return isinstance(node, ast.Call) and (
        (isinstance(node.func, ast.Name) and node.func.id == name)
        or (isinstance(node.func, ast.Attribute) and node.func.attr == name)
    )


for port in sorted(root.glob("benchmark/*/form*/test_*.py")) + sorted(root.glob("examples/**/test_*.py")):
    tree = ast.parse(port.read_text())
    plain = other = 0
    top_ids = set()
    for st in tree.body:
        if isinstance(st, ast.Assign) and len(st.targets) == 1 and isinstance(st.targets[0], ast.Name) and is_call(st.value, "case"):
            plain += 1
            top_ids.add(id(st.value))
    for node in ast.walk(tree):
        if is_call(node, "case") and id(node) not in top_ids:
            other += 1
    print(f"{port.relative_to(root)}: case() bound by one plain name {plain}, any other way {other}")

for orig in sorted(root.glob("benchmark/*/pytest/test_*.py")):
    tree = ast.parse(orig.read_text())
    marks = rows = computed = with_ids = 0
    for node in ast.walk(tree):
        if is_call(node, "parametrize"):
            marks += 1
            if any(k.arg == "ids" for k in node.keywords):
                with_ids += 1
            vals = node.args[1] if len(node.args) > 1 else None
            if isinstance(vals, (ast.List, ast.Tuple)):
                rows += len(vals.elts)
            else:
                computed += 1
    print(f"{orig.relative_to(root)}: parametrize {marks}, literal rows {rows}, computed iterables {computed}, with ids= {with_ids}")
```

```
benchmark/flaskr-blog/form/test_blog.py: case() bound by one plain name 7, any other way 0
benchmark/flaskr-blog/form-2/test_blog.py: case() bound by one plain name 7, any other way 0
benchmark/flaskr-blog/form-none/test_blog.py: case() bound by one plain name 7, any other way 0
benchmark/loguru-format/form/test_add_option_format.py: case() bound by one plain name 16, any other way 0
benchmark/loguru-format/form-none/test_add_option_format.py: case() bound by one plain name 16, any other way 0
examples/blocked/test_due_dates.py: case() bound by one plain name 1, any other way 0
examples/tests/test_loans.py: case() bound by one plain name 3, any other way 0
examples/tests/test_members.py: case() bound by one plain name 2, any other way 0
benchmark/flaskr-blog/pytest/test_blog.py: parametrize 3, literal rows 7, computed iterables 0, with ids= 0
benchmark/loguru-format/pytest/test_add_option_format.py: parametrize 4, literal rows 16, computed iterables 0, with ids= 0
```

**Result:** the three forms of flaskr bind the same 7 names to their cases, and the two forms of loguru the same 16. With the 6 cases of the examples, that makes 29 distinct cases, and each is `name = case(…)` at the top of its module. The pytest originals give their 23 rows as literal lists, with no `ids=`. The matcher counts a plain `name = case(…)` and any other call of `case`. It does not count a `case` under another name.

### 2. The ids that pytest 9.0.3 gives

`test_ids.py` copies two `parametrize` marks of the loguru original:

```python
import pytest

@pytest.mark.parametrize(("message", "format", "expected"), [("a", "Message: {message}", "Message: a\n"), ("b", "Nope", "Nope\n")])
def test_format(message, format, expected): pass

@pytest.mark.parametrize("format", [-1, 3.4, object()])
def test_invalid_format(format): pass
```

`pytest -q --collect-only -p no:cacheprovider test_ids.py`:

```
test_ids.py::test_format[a-Message: {message}-Message: a\n]
test_ids.py::test_format[b-Nope-Nope\n]
test_ids.py::test_invalid_format[-1]
test_ids.py::test_invalid_format[3.4]
test_ids.py::test_invalid_format[format2]
```

**Result:** pytest spells a case from the text of its inputs. The first id holds a space, `{`, `}` and `\`, and [no id of purba holds those](https://github.com/kalonji-tools/purba/blob/3088186f/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L123). An input that pytest cannot spell takes its parameter's name and its index, as `format2`.

Not checked:

- A suite beyond flaskr and loguru.
- A run of purba on a case: the fixtures crate holds no case yet.
- macOS.

Assisted-by: Claude:claude-opus-5-5
