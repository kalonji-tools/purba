## Probe: post pass 1, P1

Runs the wheel built from `a41c4b72` on two modules in a scratch folder, and runs two calls on the Python of that wheel. The checkout of the wheel has no change.

```text
head: a41c4b72 docs(decisions): record what selection refuses of a case (#1537); status: 0 changed files
$ purba test_third.py
test_third.py::test_lend::extra passed
    ⚠ suppressed [value-by-position] extra passes 3 inputs by position: name each: member=…, library=…
      reason: the probe passes a third value by position
1 case: 1 passed; 1 suppressed
(exit 0)
$ purba test_one_check.py
test_one_check.py::test_add::first passed
    ⚠ suppressed [computed-expected] line 8 computes len("x"), and an expected value is a literal
      reason: the probe breaks the check in the test and in its cases
    ⚠ suppressed [computed-expected] first gives want the value len("ab") (line 11), and an expected value is a literal; second gives want the value len("abc") (line 12), and an expected value is a literal
      reason: the probe breaks the check in the test and in its cases
test_one_check.py::test_add::second passed
    ⚠ suppressed [computed-expected] line 8 computes len("x"), and an expected value is a literal
      reason: the probe breaks the check in the test and in its cases
2 cases: 2 passed; 3 suppressed
(exit 0)
$ python -I python_calls.py
3.12.14 cpython
test_lend("a", "b", "c") -> TypeError: test_lend() takes 2 positional arguments but 3 were given
test_add(5, n=1, want=2) -> TypeError: test_add() got multiple values for argument 'n'
(exit 0)
```

<details><summary>The script and the modules</summary>

```bash
#!/usr/bin/env bash
# Runs the wheel built from a41c4b72 on copies of modules in the probe folder.
set -u
checkout="$CHECKOUT"  # the checkout of a41c4b72 whose wheel the run uses
venv="$checkout/target/wheel-venv/bin"
cd "$(dirname "$0")/probe" || exit 2
echo "head: $(git -C "$checkout" log -1 --format='%h %s'); status: $(git -C "$checkout" status --short | wc -l) changed files"
for module in test_third.py test_one_check.py; do
  echo "\$ purba $module"
  PATH="$venv:$PATH" purba "$module" 2>&1
  echo "(exit $?)"
done
echo "\$ python -I python_calls.py"
"$venv/python" -I python_calls.py 2>&1
echo "(exit $?)"
```

`pyproject.toml` holds `[tool.purba]` alone.

```python
# test_third.py
from purba import case


# purba: suppress[value-by-position] the probe passes a third value by position
def test_lend(member: str, library: str) -> None:
    got = member + library
    assert got == "ab"


extra = case(test_lend, "a", "b", "c")
```

```python
# test_one_check.py
from purba import case


# purba: suppress[computed-expected] the probe breaks the check in the test and in its cases
def test_add(n: int, want: int) -> None:
    got = n + 1
    assert got == want
    assert got - n == len("x")


first = case(test_add, n=1, want=len("ab"))
second = case(test_add, n=2, want=len("abc"))
```

```python
# python_calls.py
import sys


def test_lend(member: str, library: str) -> None: ...


def test_add(n: int, want: int) -> None: ...


print(sys.version.split()[0], sys.implementation.name)
for label, call in (
    ('test_lend("a", "b", "c")', lambda: test_lend("a", "b", "c")),
    ("test_add(5, n=1, want=2)", lambda: test_add(5, n=1, want=2)),
):
    try:
        call()
        print(label, "-> no raise")
    except TypeError as error:
        print(label, "-> TypeError:", error)
```

</details>

