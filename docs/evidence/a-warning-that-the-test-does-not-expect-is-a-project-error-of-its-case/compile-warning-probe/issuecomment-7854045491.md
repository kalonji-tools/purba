## Probe at `289ff3ac`: a helper that warns as it compiles blocks the load only on the first run

**The test module imports a helper whose source holds `"\d"`. The first run blocks the module, and the second run passes.** CPython compiles the helper under the `import` line of the test module, so the load counts the `SyntaxWarning`. The first run writes `__pycache__/helper.cpython-312.pyc`, so the second run compiles nothing.

The wheel is the one of [the probe at `289ff3ac`](https://github.com/kalonji-tools/purba/pull/1632#issuecomment-7853834495), on CPython 3.12.14. The folder holds `pyproject.toml` with `[tool.purba]`. `<purba>` stands for the venv's `purba`.

```text
$ cat helper.py
PATTERN = "\d+"
$ cat test_uses_helper.py
from helper import PATTERN


def test_one():
    got = len(PATTERN)
    assert got == 3
$ ls __pycache__
"__pycache__": No such file or directory (os error 2)
$ env PYTHONPATH=. <purba> test_uses_helper.py
test_uses_helper.py project error: [unexpected-warning] importing the file gave SyntaxWarning: invalid escape sequence '\d' (helper.py:1)
test_uses_helper.py::test_one blocked: test_uses_helper.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit=4
stderr:
$ ls __pycache__
helper.cpython-312.pyc
$ env PYTHONPATH=. <purba> test_uses_helper.py
test_uses_helper.py::test_one passed
1 case: 1 passed
exit=0
stderr:
```
