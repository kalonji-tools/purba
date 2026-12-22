## Probe: the 1015 form and pytest on dogpile.cache's `test_dbm_backend.py`, and the two shapes in the 9 pinned suites

The person picked dogpile.cache's [`tests/cache/test_dbm_backend.py`](https://github.com/sqlalchemy/dogpile.cache/blob/dc9f42331aeb796694c0d04b9a8cd01cbaa4e09d/tests/cache/test_dbm_backend.py#L41-L47) at `dc9f4233` as the second port. The original defines `DBMBackendTest` under `if has_fcntl:` at L41, and `DBMMutexFileTest` under another at L108. The [rating of #1438](https://github.com/kalonji-tools/purba/tree/7d7d4d03/prototypes/1015-form/rating-1438/benchmark) cut the file to four classes and ported it. Its port binds two `case(…)` under `if has_fcntl:` ([L114-L116](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/rating-1438/benchmark/form/tests/test_dbm_backend.py#L114-L116)).

The probe ran the 1015 runner at `7d7d4d03` and pytest 9.2.0 on CPython 3.12.15, with dogpile.cache 1.5.1 installed from `dc9f4233`, on Linux 7.3.6. Each row ran in a fresh copy, with a `TMPDIR` of its own. "fcntl fails" means that the copy imports a module that does not exist in place of `fcntl`.

| row | what ran | outcome |
|---|---|---|
| P1 | pytest, the cut original | 8 passed |
| P2 | pytest, the cut original, fcntl fails | 6 passed, and no line names `DBMBackendTest` |
| P3 | the 1015 form, `FORM_DEFAULTS=stay`, the 1438 port | 8 passed, `dbm_set_get_value` and `dbm_delete` among them |
| P4 | the same, fcntl fails | 6 passed, and no line names the two cases under the `if` |
| P5 | the 1015 form, `FORM_DEFAULTS=none`, the 1438 port | 8 refused: the port keeps `db: str = use(DbmFile)` as a default |
| P6 | P3, with `condition_delete = case(test_backend_delete, config_args=proxy)` added at L134 | the case at L121 refused, the case at L134 runs as `condition_delete`, exit 1 |
| P7 | P3, with one `case(…)` under a `for` of two passes | the case of the first pass refused, the last runs as `looped`, exit 1 |
| P8 | P3, with a test whose `def` sits under `if has_fcntl:` | refused, and its line says that its source is not a `def` of this file |

P6 prints this line for the case at L121, whose line reads `condition_delete = case(…)`:

```text
   ! a case of test_backend_delete at line 121 has no name, so the run cannot show it: bind each case to a name of its own, `name = case(test, …)`, once
```

So the 1015 form runs a `case(…)` under a statement, and runs the last `case(…)` of a name bound again. Where the condition fails, the case is gone, and no line says so. pytest does the same with the original's class. P5 shows that the 1438 port of the form needs a new port under the form with no defaults that [#1451](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7629067748) decided.

### The two shapes in the 9 pinned suites

The scan read each test file of the 9 suites of [`projects.txt`](https://github.com/kalonji-tools/purba/blob/8e712dbffa95985777551b4d9d5c743083c8ba29/prototypes/1015-rules-cost/projects.txt), with Python's `ast` on CPython 3.12.15. It counts 189 files and 1899 tests, as [the count of #1494](https://github.com/kalonji-tools/purba/issues/1494#issuecomment-7673585836) does. A row of a `parametrize` list becomes a `case(…)` in a port, so a row under a statement is where a port could write a `case(…)` under a statement.

| shape | files | where |
|---|--:|---|
| a test under `if`, at the module's level | 1 | `six/test_six.py` L489-L510, under `if six.PY3:` and its `else:` |
| rows of a `parametrize` list built under a `for`, at the module's level | 1 | `requests/tests/test_lowlevel.py` L289, the `parametrize` of `_proxy_combos` |
| a row with a skip mark | 1 | `requests/tests/test_utils.py` L56, in the class `TestSuperLen` |
| a test name bound twice, at the module's level | 0 | |
| two rows with one id | 0 | |

No file of the 9 suites binds a test name twice or gives two rows one id. The rating seeds a name bound again.

Not checked: suites other than the 9 and dogpile.cache, and a test or a list of rows under a statement inside a class or a function.

<details><summary><code>probe.sh</code></summary>

```bash
#!/usr/bin/env bash
# Throwaway probe for #1501: what the 1015 form (runner at 7d7d4d03) and pytest do with the
# shapes that the candidate refuses, on dogpile.cache's test_dbm_backend.py (dc9f4233) as the
# 1438 rating cut and ported it. Each row runs in a fresh copy with a TMPDIR of its own.
# Usage: bash probe.sh <purba checkout> <venv>   (writes nothing outside a mktemp folder)
set -uo pipefail
REPO="$1"
PY="$2/bin/python"
BASE=7d7d4d03
W="$(mktemp -d)"
trap 'rm -rf "${W}"' EXIT

show() { git -C "${REPO}" show "${BASE}:prototypes/1015-form/$1"; }
edit() { # $1 = file, $2 = old, $3 = new: replace the first match, or fail
  "${PY}" -I -c 'import sys; p, a, b = sys.argv[1:]; s = open(p).read(); assert a in s, a; open(p, "w").write(s.replace(a, b, 1))' "$@"
}
form_copy() { # a version folder of the form: run.py, cases.py, tests/test_dbm_backend.py
  local d
  d="$(mktemp -d -p "${W}")"
  mkdir -p "${d}/tests" "${d}/tmp"
  show run.py >"${d}/run.py"
  show cases.py >"${d}/cases.py"
  show rating-1438/benchmark/form/tests/test_dbm_backend.py >"${d}/tests/test_dbm_backend.py"
  echo "${d}"
}
pytest_copy() {
  local d
  d="$(mktemp -d -p "${W}")"
  mkdir -p "${d}/tests" "${d}/tmp"
  show rating-1438/benchmark/pytest/tests/test_dbm_backend.py >"${d}/tests/test_dbm_backend.py"
  show rating-1438/benchmark/pytest/pyproject.toml >"${d}/pyproject.toml" # python_classes = "*Test"
  echo "${d}"
}
run_form() { # $1 = folder, then env assignments
  local d="$1"
  shift
  (cd "${d}" && env TMPDIR="${d}/tmp" "$@" "${PY}" run.py tests 2>&1; echo "exit $?")
}
run_pytest() {
  local d="$1"
  (cd "${d}" && TMPDIR="${d}/tmp" "${PY}" -m pytest -q -rA -p no:cacheprovider tests 2>&1 | grep -E 'PASSED|SKIPPED|FAILED|ERROR|passed|failed|error'; echo "exit ${PIPESTATUS[0]}")
}
no_fcntl() { edit "$1/tests/test_dbm_backend.py" "import fcntl" "import _no_fcntl_on_this_platform"; }

echo "## P1 pytest, the original, on Linux"
d="$(pytest_copy)"
run_pytest "${d}"

echo
echo "## P2 pytest, the original, where import fcntl fails"
d="$(pytest_copy)"
no_fcntl "${d}"
run_pytest "${d}"

echo
echo "## P3 the 1015 form, FORM_DEFAULTS=stay, the 1438 port as it is"
d="$(form_copy)"
run_form "${d}" FORM_DEFAULTS=stay

echo
echo "## P4 the 1015 form, FORM_DEFAULTS=stay, where import fcntl fails"
d="$(form_copy)"
no_fcntl "${d}"
run_form "${d}" FORM_DEFAULTS=stay

echo
echo "## P5 the 1015 form, FORM_DEFAULTS=none, the 1438 port as it is"
d="$(form_copy)"
run_form "${d}" FORM_DEFAULTS=none

echo
echo "## P6 the 1015 form, stay: the module binds condition_delete again, a copied case whose name was kept"
d="$(form_copy)"
printf '\n\ncondition_delete = case(test_backend_delete, config_args=proxy)\n' >>"${d}/tests/test_dbm_backend.py"
grep -n 'condition_delete = ' "${d}/tests/test_dbm_backend.py"
run_form "${d}" FORM_DEFAULTS=stay

echo
echo "## P7 the 1015 form, stay: a case under a for"
d="$(form_copy)"
printf '\n\nfor _args in (condition, proxy):\n    looped = case(test_backend_delete, config_args=_args)\n' >>"${d}/tests/test_dbm_backend.py"
grep -n 'looped = ' "${d}/tests/test_dbm_backend.py"
run_form "${d}" FORM_DEFAULTS=stay

echo
echo "## P8 the 1015 form, stay: a test whose def sits under an if (main refuses it)"
d="$(form_copy)"
printf '\n\nif has_fcntl:\n\n    def test_under_if() -> None:\n        assert has_fcntl\n' >>"${d}/tests/test_dbm_backend.py"
grep -n 'def test_under_if' "${d}/tests/test_dbm_backend.py"
run_form "${d}" FORM_DEFAULTS=stay
```

</details>

<details><summary>its output</summary>

```text
## P1 pytest, the original, on Linux
PASSED tests/test_dbm_backend.py::DBMBackendTest::test_backend_set_get_value
PASSED tests/test_dbm_backend.py::DBMBackendTest::test_backend_delete
PASSED tests/test_dbm_backend.py::DBMBackendConditionTest::test_backend_set_get_value
PASSED tests/test_dbm_backend.py::DBMBackendConditionTest::test_backend_delete
PASSED tests/test_dbm_backend.py::DBMBackendProxyTest::test_backend_set_get_value
PASSED tests/test_dbm_backend.py::DBMBackendProxyTest::test_backend_delete
PASSED tests/test_dbm_backend.py::DBMBackendNoLockTest::test_backend_set_get_value
PASSED tests/test_dbm_backend.py::DBMBackendNoLockTest::test_backend_delete
8 passed in 0.07s
exit 0

## P2 pytest, the original, where import fcntl fails
PASSED tests/test_dbm_backend.py::DBMBackendConditionTest::test_backend_set_get_value
PASSED tests/test_dbm_backend.py::DBMBackendConditionTest::test_backend_delete
PASSED tests/test_dbm_backend.py::DBMBackendProxyTest::test_backend_set_get_value
PASSED tests/test_dbm_backend.py::DBMBackendProxyTest::test_backend_delete
PASSED tests/test_dbm_backend.py::DBMBackendNoLockTest::test_backend_set_get_value
PASSED tests/test_dbm_backend.py::DBMBackendNoLockTest::test_backend_delete
6 passed in 0.05s
exit 0

## P3 the 1015 form, FORM_DEFAULTS=stay, the 1438 port as it is
── tests/test_dbm_backend.py
 test_backend_set_get_value  (tests/test_dbm_backend.py:77)
   ✓ dbm_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ condition_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ proxy_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ no_lock_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
 test_backend_delete  (tests/test_dbm_backend.py:84)
   ✓ dbm_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ condition_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ proxy_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ no_lock_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
══ 8 cases: 8 passed · 0 failed · 0 refused · 0 blocked   (8 checks held) · seed 703701 · slowest proxy_set_get_value (tests/test_dbm_backend.py:125) 0.03 s
exit 0

## P4 the 1015 form, FORM_DEFAULTS=stay, where import fcntl fails
── tests/test_dbm_backend.py
 test_backend_set_get_value  (tests/test_dbm_backend.py:77)
   ✓ condition_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ proxy_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ no_lock_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
 test_backend_delete  (tests/test_dbm_backend.py:84)
   ✓ condition_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ proxy_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ no_lock_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
══ 6 cases: 6 passed · 0 failed · 0 refused · 0 blocked   (6 checks held) · seed 551131 · slowest condition_delete (tests/test_dbm_backend.py:121) 0.03 s
exit 0

## P5 the 1015 form, FORM_DEFAULTS=none, the 1438 port as it is
── tests/test_dbm_backend.py
 test_backend_set_get_value  (tests/test_dbm_backend.py:77)
   ! refused: test_backend_set_get_value has cases, so each case names each input:
       drop the default of db, `= use(DbmFile)`; give `db=use(DbmFile)` in dbm_set_get_value (line 115), condition_set_get_value (line 120), proxy_set_get_value (line 125), no_lock_set_get_value (line 130)
     so none of its 4 case(s) runs
 test_backend_delete  (tests/test_dbm_backend.py:84)
   ! refused: test_backend_delete has cases, so each case names each input:
       drop the default of db, `= use(DbmFile)`; give `db=use(DbmFile)` in dbm_delete (line 116), condition_delete (line 121), proxy_delete (line 126), no_lock_delete (line 131)
     so none of its 4 case(s) runs
══ 8 cases: 0 passed · 0 failed · 8 refused · 0 blocked   (0 checks held) · seed 32695
exit 1

## P6 the 1015 form, stay: the module binds condition_delete again, a copied case whose name was kept
121:condition_delete = case(test_backend_delete, config_args=condition)
134:condition_delete = case(test_backend_delete, config_args=proxy)
── tests/test_dbm_backend.py
   ! a case of test_backend_delete at line 121 has no name, so the run cannot show it: bind each case to a name of its own, `name = case(test, …)`, once
 test_backend_set_get_value  (tests/test_dbm_backend.py:77)
   ✓ dbm_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ condition_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ proxy_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ no_lock_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
 test_backend_delete  (tests/test_dbm_backend.py:84)
   ✓ dbm_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ proxy_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ no_lock_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ condition_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
══ 9 cases: 8 passed · 0 failed · 1 refused · 0 blocked   (8 checks held) · seed 290808 · slowest dbm_set_get_value (tests/test_dbm_backend.py:115) 0.04 s
exit 1

## P7 the 1015 form, stay: a case under a for
135:    looped = case(test_backend_delete, config_args=_args)
── tests/test_dbm_backend.py
   ! a case of test_backend_delete at line 135 has no name, so the run cannot show it: bind each case to a name of its own, `name = case(test, …)`, once
 test_backend_set_get_value  (tests/test_dbm_backend.py:77)
   ✓ dbm_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ condition_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ proxy_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ no_lock_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
 test_backend_delete  (tests/test_dbm_backend.py:84)
   ✓ dbm_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ condition_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ proxy_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ no_lock_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ looped › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
══ 10 cases: 9 passed · 0 failed · 1 refused · 0 blocked   (9 checks held) · seed 793572 · slowest proxy_delete (tests/test_dbm_backend.py:126) 0.03 s
exit 1

## P8 the 1015 form, stay: a test whose def sits under an if (main refuses it)
136:    def test_under_if() -> None:
── tests/test_dbm_backend.py
 test_backend_set_get_value  (tests/test_dbm_backend.py:77)
   ✓ dbm_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ condition_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ proxy_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
   ✓ no_lock_set_get_value › backend.get_serialized(some_key) == b'some value'   b'some value'
 test_backend_delete  (tests/test_dbm_backend.py:84)
   ✓ dbm_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ condition_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ proxy_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
   ✓ no_lock_delete › isinstance(backend.get_serialized(some_key), NoValue)   <dogpile.cache.api.NoValue object>
 test_under_if  (tests/test_dbm_backend.py:136)
   ! refused:
       its source is not a `def` of this file
     so none of its 1 case(s) runs
══ 9 cases: 8 passed · 0 failed · 1 refused · 0 blocked   (8 checks held) · seed 6463 · slowest proxy_set_get_value (tests/test_dbm_backend.py:125) 0.03 s
exit 1
```

</details>

<details><summary><code>scan.py</code></summary>

```python
"""Throwaway: in the test files of the 9 pinned suites, where does a test, or a row of
a parametrize list, sit under a statement at the module's level, and where does a
module bind one test name twice or give two rows one id?

A ported row becomes a `case(...)`, so each such place is where a port could write a
`case(...)` under a statement, or bind one name twice.
A test file is test_*.py or *_test.py, as in prototypes/1040-import-scan.
Usage: python -I scan.py <folder of the 9 clones>
"""

import ast
import collections
import os
import sys

BLOCKS = (ast.If, ast.Try, ast.For, ast.While, ast.With, ast.Match)
if hasattr(ast, "TryStar"):
    BLOCKS += (ast.TryStar,)


def is_test_def(node):
    if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
        return node.name.startswith("test")
    if isinstance(node, ast.ClassDef):
        return node.name.startswith("Test") or node.name.endswith("Test")
    return False


def walk_block(node):
    """Each node under a block, not entering a def or class body."""
    for child in ast.iter_child_nodes(node):
        yield child
        if not isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.Lambda)):
            yield from walk_block(child)


def call_name(call):
    f = call.func
    parts = []
    while isinstance(f, ast.Attribute):
        parts.append(f.attr)
        f = f.value
    if isinstance(f, ast.Name):
        parts.append(f.id)
    return ".".join(reversed(parts))


def scan(path, out):
    src = open(path, encoding="utf-8").read()
    tree = ast.parse(src, path)
    tests = 0
    defs = collections.defaultdict(list)
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name.startswith("test"):
            tests += 1
            defs[node.name].append(node.lineno)
    for name, lines in defs.items():
        if len(lines) > 1:
            out["test name bound twice"].append(f"{path}:{lines} {name}")
    # names that a block at the module's level binds or changes
    changed_in_block = collections.defaultdict(list)
    for node in tree.body:
        if not isinstance(node, BLOCKS):
            continue
        kind = type(node).__name__.lower()
        for sub in walk_block(node):
            if is_test_def(sub):
                out[f"test under `{kind}`"].append(f"{path}:{sub.lineno} {sub.name}")
            if isinstance(sub, ast.Call) and isinstance(sub.func, ast.Attribute) and sub.func.attr in ("append", "extend", "insert") and isinstance(sub.func.value, ast.Name):
                changed_in_block[sub.func.value.id].append((kind, sub.lineno))
            if isinstance(sub, ast.AugAssign) and isinstance(sub.target, ast.Name):
                changed_in_block[sub.target.id].append((kind, sub.lineno))
            if isinstance(sub, ast.Assign):
                for t in sub.targets:
                    if isinstance(t, ast.Name):
                        changed_in_block[t.id].append((kind, sub.lineno))
    # module-level loops that build names (a list of rows)
    for node in ast.walk(tree):
        if not isinstance(node, ast.Call) or not call_name(node).endswith("mark.parametrize"):
            continue
        rows = node.args[1] if len(node.args) > 1 else next((k.value for k in node.keywords if k.arg == "argvalues"), None)
        if isinstance(rows, ast.Name) and rows.id in changed_in_block:
            kinds = sorted({k for k, _ in changed_in_block[rows.id]})
            out["parametrize rows changed under a statement"].append(f"{path}:{node.lineno} {rows.id} ({', '.join(kinds)})")
        if rows is not None:
            for sub in ast.walk(rows):
                if isinstance(sub, (ast.IfExp,)):
                    out["parametrize rows with a conditional expression"].append(f"{path}:{node.lineno}")
                    break
                if isinstance(sub, ast.comprehension) and sub.ifs:
                    out["parametrize rows with a filtered comprehension"].append(f"{path}:{node.lineno}")
                    break
            for sub in ast.walk(rows):
                if isinstance(sub, ast.Call) and call_name(sub).endswith("param"):
                    for k in sub.keywords:
                        if k.arg == "marks" and "skip" in ast.unparse(k.value):
                            out["row with a skip mark"].append(f"{path}:{sub.lineno} {ast.unparse(k.value)[:60]}")
        ids = next((k.value for k in node.keywords if k.arg == "ids"), None)
        if isinstance(ids, (ast.List, ast.Tuple)):
            texts = [e.value for e in ids.elts if isinstance(e, ast.Constant)]
            dup = [t for t, n in collections.Counter(texts).items() if n > 1]
            if dup:
                out["two rows with one id"].append(f"{path}:{node.lineno} {dup}")
    return tests


def main(root):
    out = collections.defaultdict(list)
    files = tests = 0
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d != ".git")
        for f in sorted(filenames):
            if f.endswith(".py") and (f.startswith("test_") or f.endswith("_test.py")):
                files += 1
                tests += scan(os.path.relpath(os.path.join(dirpath, f), root), out)
    print(f"test files: {files}, top-level tests: {tests}")
    for key in (
        "test under `if`", "test under `try`", "test under `for`", "test under `with`", "test under `while`", "test under `match`",
        "parametrize rows changed under a statement", "parametrize rows with a conditional expression",
        "parametrize rows with a filtered comprehension", "row with a skip mark",
        "test name bound twice", "two rows with one id",
    ):
        hits = out.get(key, [])
        print(f"{key}: {len(hits)} in {len({h.split(':')[0] for h in hits})} files")
        for h in hits:
            print(f"  {h}")


if __name__ == "__main__":
    os.chdir(sys.argv[1])
    main(".")
```

</details>

<details><summary>its output</summary>

```text
test files: 189, top-level tests: 1899
test under `if`: 4 in 1 files
  six/test_six.py:489 test_b
  six/test_six.py:496 test_u
  six/test_six.py:503 test_b
  six/test_six.py:510 test_u
test under `try`: 0 in 0 files
test under `for`: 0 in 0 files
test under `with`: 0 in 0 files
test under `while`: 0 in 0 files
test under `match`: 0 in 0 files
parametrize rows changed under a statement: 1 in 1 files
  requests/tests/test_lowlevel.py:289 _proxy_combos (for)
parametrize rows with a conditional expression: 0 in 0 files
parametrize rows with a filtered comprehension: 0 in 0 files
row with a skip mark: 1 in 1 files
  requests/tests/test_utils.py:56 pytest.mark.skipif('cStringIO is None')
test name bound twice: 0 in 0 files
two rows with one id: 0 in 0 files
```

</details>

Assisted-by: Claude:claude-opus-5-5
