## Resolved

**No. Selection does not refuse a module that defines `setup_module` or `setup_function`. purba calls no such function, and the record of the reset at the top of a module says so.** The person decided this on 2026-12-13, in one round on this issue.

1. **Selection reads no function by a name that another test runner calls.** A test module that defines `setup_module` or `setup_function` runs as any other module. Each of its tests runs with no call of the function.
2. **A tester learns it from the record of the reset at the top of a module.** [Write the record that a module resets what its import left with a call at its top, and that a test has no @before](https://github.com/kalonji-tools/purba/issues/1503) gains one sentence: purba calls no `setup_module` or `setup_function`, and no line names such a function.
3. **No strict check, so no name and no tier.** Item 2 of Decide does not apply.

| fact that the person weighed | source |
|---|---|
| on `main`, purba calls neither `setup_module` nor `setup_function`, and the test that needed the reset fails, reading `['builtin', 'ann']`; since that probe, `main` changed only docs, up to `61b2e5e8` | [the probe, 5](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096) |
| of the 189 test files of the 9 pinned suites, none defines `setup_module`, `teardown_module`, `setUpModule`, `tearDownModule`, `setup_function` or `teardown_function` at the module's level | the count, below |
| 12 such functions sit in a class, in 6 files, and selection already refuses each test in a class | the count, below, and [a test returns nothing, L97](https://github.com/kalonji-tools/purba/blob/61b2e5e8/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L97) |
| 119 of those 189 files import pytest, and selection refuses that import as `foreign-framework` | [a test module imports no other test framework, L12 and L28](https://github.com/kalonji-tools/purba/blob/61b2e5e8/docs/decisions/a-test-module-imports-no-other-test-framework.md?plain=1#L12-L28) |
| a `pytestmark` binding enforces no practice of its own, so its issue closed with no build | [Refuse pytestmark, since purba has no mark for a module](https://github.com/kalonji-tools/purba/issues/1029#issuecomment-6928339510) |
| purba does not read `conftest.py`, because a test names what affects it | [purba runs inside the tester's interpreter, L45](https://github.com/kalonji-tools/purba/blob/61b2e5e8/docs/decisions/purba-runs-inside-the-testers-interpreter.md?plain=1#L45) |
| a module resets what its import left with a call at its top | [Does a test keep @before(fn), which runs a function at the start of each of its cases?](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7673456248) |

The option that the person rejected:

- **Selection refuses such a function under `foreign-framework`.** The line would name the function. No file of the 9 pinned suites holds one. The refusal would also refuse a module that defines `setup_module` and calls it at its top, which is the reset that purba asks for.

The costs that the person accepted:

- **The line of a test that needed the function names no function.**
- **A `teardown_function` that a suite from pytest keeps does not run, and no line names it.** The checks of the tree that [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](https://github.com/kalonji-tools/purba/blob/61b2e5e8/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md) records can name a case that leaves a file. `main` does not build them yet.

Not checked:

- Suites other than the 9 pinned suites.
- macOS: the probe ran on Linux.

<details>
<summary>The count</summary>

The 9 suites at the commits of [`projects.txt`](https://github.com/kalonji-tools/purba/blob/8e712dbffa95985777551b4d9d5c743083c8ba29/prototypes/1015-rules-cost/projects.txt), read with Python's `ast` on CPython 3.12. A test file is `test_*.py` or `*_test.py`, as in [the scan of the imports of pytest](https://github.com/kalonji-tools/purba/blob/ab88b2287570d8b8c68d75cb71a3611268792ee4/prototypes/1040-import-scan/runs/scan.txt), which counts the same 189 files and 1899 tests.

```text
test files: 189, top-level tests: 1899
files with a module-level hook: 0
files without a pytest import among them: 0
class-level hooks (tests in a class are refused already): 12
  dateutil/tests/test_parser.py: 1 (setup_class)
  dateutil/tests/test_tz.py: 3 (setUp)
  pyflakes/pyflakes/test/test_api.py: 4 (setUp, tearDown)
  requests/tests/test_structures.py: 2 (setup)
  schedule/test_schedule.py: 1 (setUp)
  six/test_six.py: 1 (teardown_method)
```

A `grep` of every `.py` file of the 9 clones, at any indent, for `def setup_module`, `def teardown_module`, `def setUpModule`, `def tearDownModule`, `def setup_function` and `def teardown_function` finds none. A module-level `setup` or `teardown` occurs once, in `loguru/docs/conf.py`, which is not a test file.

```python
"""Throwaway: which test files of the 9 pinned suites define a function that
pytest (or unittest) calls by its name alone, and does each import pytest.

A test file is test_*.py or *_test.py, as in prototypes/1040-import-scan.
Usage: python -I scan_hooks.py <folder of the 9 clones>
"""

import ast
import pathlib
import sys

MODULE_HOOKS = {
    "setup_module", "teardown_module", "setUpModule", "tearDownModule",
    "setup_function", "teardown_function",
    "setup", "teardown",  # nose style, pytest < 8 only
}
CLASS_HOOKS = {
    "setup_class", "teardown_class", "setup_method", "teardown_method",
    "setUpClass", "tearDownClass", "setUp", "tearDown", "setup", "teardown",
}


def imports_pytest(tree):
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            if any(a.name.split(".")[0] in {"pytest", "_pytest"} for a in node.names):
                return True
        if isinstance(node, ast.ImportFrom) and node.module and node.level == 0:
            if node.module.split(".")[0] in {"pytest", "_pytest"}:
                return True
    return False


def bound_names(stmt):
    if isinstance(stmt, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
        return [stmt.name]
    if isinstance(stmt, ast.Assign):
        return [t.id for t in stmt.targets if isinstance(t, ast.Name)]
    if isinstance(stmt, (ast.AnnAssign, ast.AugAssign)) and isinstance(stmt.target, ast.Name):
        return [stmt.target.id]
    if isinstance(stmt, (ast.Import, ast.ImportFrom)):
        return [(a.asname or a.name).split(".")[0] for a in stmt.names]
    return []


def main(root):
    files = sorted(
        p for p in pathlib.Path(root).rglob("*.py")
        if (p.name.startswith("test_") or p.name.endswith("_test.py")) and ".git" not in p.parts
    )
    total_tests = 0
    rows = []
    class_rows = []
    for path in files:
        tree = ast.parse(path.read_bytes(), str(path))
        tests = [s for s in tree.body if isinstance(s, (ast.FunctionDef, ast.AsyncFunctionDef)) and s.name.startswith("test")]
        total_tests += len(tests)
        hooks = []
        for stmt in tree.body:
            for name in bound_names(stmt):
                if name in MODULE_HOOKS:
                    hooks.append(f"{name}@L{stmt.lineno}")
            if isinstance(stmt, ast.ClassDef):
                for sub in stmt.body:
                    for name in bound_names(sub):
                        if name in CLASS_HOOKS:
                            class_rows.append(f"{path.relative_to(root)} {stmt.name}.{name}@L{sub.lineno}")
        if hooks:
            rows.append((str(path.relative_to(root)), hooks, imports_pytest(tree), len(tests)))
    print(f"test files: {len(files)}, top-level tests: {total_tests}")
    print(f"files with a module-level hook: {len(rows)}")
    for rel, hooks, imp, n in rows:
        print(f"  {rel}: {' '.join(hooks)} | imports pytest: {imp} | top-level tests: {n}")
    print(f"files without a pytest import among them: {sum(1 for r in rows if not r[2])}")
    print(f"class-level hooks (tests in a class are refused already): {len(class_rows)}")
    by_file = {}
    for r in class_rows:
        by_file.setdefault(r.split(' ')[0], []).append(r.split(' ')[1])
    for f, hs in by_file.items():
        print(f"  {f}: {len(hs)} ({', '.join(sorted(set(h.split('@')[0].split('.')[1] for h in hs)))})")


main(sys.argv[1])
```

</details>

Assisted-by: Claude:claude-opus-5-5
