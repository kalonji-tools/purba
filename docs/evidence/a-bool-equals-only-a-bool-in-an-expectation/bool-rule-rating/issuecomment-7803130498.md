**Probe: the commands and the output of [the probe of four suites](https://github.com/kalonji-tools/purba/issues/1611#issuecomment-7800924047).**

That comment names its plugin in words, and shows no command and no output. This comment shows each. The person ran `bash run-all.sh` in the session on 2026-12-17 at 08:23 UTC, and its output below comes from the record of that session. Each suite ran on CPython 3.12 and pytest 9.2.0, in a venv of its own, at the commit that the table of that comment names. flask ran at [`2c1b30d0`](https://github.com/pallets/flask/tree/2c1b30d0503cfb064f1cb252e6614a06915a362a).

**The counts, from the logs that the run wrote.** Three suites logged a split. loguru gives 1 assert line, freezegun 16 and click 3. No split `==` of the three compares a bool. The only split that names a bool is a `!=` of click's `Sentinel` and a bool. flask stopped at an error of collection, and more-itertools logged no split.

```text
$ ls *.log
click.log
control.log
freezegun.log
loguru.log
$ for n in loguru freezegun click; do printf "%s " $n; jq -r '"\(.op) \(.where)"' $n.log | sort -u | wc -l; done
loguru 1
freezegun 16
click 3
$ cat loguru.log freezegun.log click.log | jq -r 'select(.op == "==" and (.why | test("bool"))) | .where' | sort -u | wc -l
0
$ cat loguru.log freezegun.log click.log | jq -r 'select(.why | test("bool")) | "\(.op) \(.why)"' | sort | uniq -c
      2 != Sentinel is not bool
```

<details><summary>the output of <code>bash run-all.sh</code></summary>

The script cuts each line of a log at 220 characters.

```text
$ bash run-all.sh
== loguru
FAILED tests/test_exceptions_catch.py::test_exception_is_tuple - AttributeErr...
1 failed, 1644 passed, 47 skipped in 70.00s (0:01:10)
splits: 1
== freezegun
-- Docs: https://docs.pytest.org/en/stable/how-to/capture-warnings.html
143 passed, 6 skipped, 4 warnings in 0.90s
splits: 16
== flask
!!!!!!!!!!!!!!!!!!!! Interrupted: 1 error during collection !!!!!!!!!!!!!!!!!!!!
1 error in 0.52s
splits: 0
== click
...........................................                              [100%]
2682 passed, 24 skipped, 31000 deselected, 1 xfailed in 3.93s
splits: 29
== more-itertools
......                                     [100%]
779 passed, 21217 subtests passed in 13.14s
splits: 0

== splits, first 20 per suite
-- loguru
{"where": "/tmp/claude-probe-type-gate-68dc11/src/loguru/tests/test_exceptions_catch.py:375", "op": "==", "python": true, "gate": false, "why": "float is not int", "left": "2.0", "right": "2"}
-- freezegun
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_asyncio.py:21", "op": "==", "python": true, "gate": false, "why": "float is not int", "left": "86400.0", "right": "86400"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_asyncio.py:23", "op": "==", "python": true, "gate": false, "why": "float is not int", "left": "172800.0", "right": "172800"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_asyncio.py:31", "op": "==", "python": true, "gate": false, "why": "float is not int", "left": "86400.0", "right": "86400"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_asyncio.py:78", "op": "==", "python": true, "gate": false, "why": "[0]: float is not int", "left": "[86400.0]", "right": "[86400]"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_class_import.py:47", "op": "!=", "python": true, "gate": false, "why": "type is not FakeDatetimeMeta", "left": "<class 'datetime.datetime'>", "right"
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_class_import.py:57", "op": "!=", "python": true, "gate": false, "why": "type is not FakeDatetimeMeta", "left": "<class 'datetime.datetime'>", "right"
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:662", "op": "!=", "python": true, "gate": false, "why": "type is not FakeDatetimeMeta", "left": "<class 'datetime.datetime'>", "right": 
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:663", "op": "!=", "python": true, "gate": false, "why": "type is not FakeDatetimeMeta", "left": "<class 'datetime.datetime'>", "right": 
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:664", "op": "!=", "python": true, "gate": false, "why": "type is not FakeDateMeta", "left": "<class 'datetime.date'>", "right": "<class 
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:665", "op": "!=", "python": true, "gate": false, "why": "type is not FakeDateMeta", "left": "<class 'datetime.date'>", "right": "<class 
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:738", "op": "==", "python": true, "gate": false, "why": "int is not float", "left": "1425513600000000000", "right": "1.4255136e+18"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:740", "op": "==", "python": true, "gate": false, "why": "int is not float", "left": "1425513600", "right": "1425513600.0"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:750", "op": "!=", "python": true, "gate": false, "why": "int is not float", "left": "1797495802721037411", "right": "1.4255136e+18"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:752", "op": "!=", "python": true, "gate": false, "why": "int is not float", "left": "1797495802", "right": "1425513600.0"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:766", "op": "==", "python": true, "gate": false, "why": "int is not float", "left": "1326499200000000000", "right": "1.3264992e+18"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/freezegun/tests/test_datetimes.py:769", "op": "!=", "python": true, "gate": false, "why": "int is not float", "left": "1797495802727073589", "right": "1.3264992e+18"}
-- flask
-- click
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_termui.py:152", "op": "==", "python": true, "gate": false, "why": "float is not int", "left": "5.0", "right": "5"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_termui.py:152", "op": "==", "python": true, "gate": false, "why": "float is not int", "left": "0.0", "right": "0"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_testing.py:399", "op": "==", "python": true, "gate": false, "why": "_Environ is not dict", "left": "environ({'PYTHONDONTWRITEBYTECODE': '1', 'PYTHONPATH'
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not NoneType", "left": "Sentinel.UNSET", "right": "None"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not bool", "left": "Sentinel.UNSET", "right": "True"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not bool", "left": "Sentinel.UNSET", "right": "False"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not int", "left": "Sentinel.UNSET", "right": "0"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not int", "left": "Sentinel.UNSET", "right": "1"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not float", "left": "Sentinel.UNSET", "right": "0.0"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not float", "left": "Sentinel.UNSET", "right": "1.0"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not complex", "left": "Sentinel.UNSET", "right": "0j"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not complex", "left": "Sentinel.UNSET", "right": "1j"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not Decimal", "left": "Sentinel.UNSET", "right": "Decimal('0')
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not Decimal", "left": "Sentinel.UNSET", "right": "Decimal('1')
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not Fraction", "left": "Sentinel.UNSET", "right": "Fraction(0,
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not Fraction", "left": "Sentinel.UNSET", "right": "Fraction(1,
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not str", "left": "Sentinel.UNSET", "right": "''"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not str", "left": "Sentinel.UNSET", "right": "'a'"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not str", "left": "Sentinel.UNSET", "right": "'UNSET'"}
{"where": "/tmp/claude-probe-type-gate-68dc11/src/click/tests/test_utils/test_sentinel.py:55", "op": "!=", "python": true, "gate": false, "why": "Sentinel is not str", "left": "Sentinel.UNSET", "right": "'Sentinel.UNSET'
-- more-itertools

```

</details>

<details><summary><code>run-all.sh</code>, <code>run-probe.sh</code> and <code>setup-venvs.sh</code></summary>

```bash
#!/usr/bin/env bash
# Runs each cloned suite's tests through the type-gate probe, then prints the splits it logged.
# A split = an `==` or `!=` of a passing assert where Python and the type gate disagree.
set -uo pipefail
P=/tmp/claude-probe-type-gate-68dc11
for n in loguru freezegun flask click more-itertools; do
  echo "== $n"
  PY="$P/venvs/$n/bin/python" timeout 600 bash "$P/run-probe.sh" "$n" "$P/src/$n" tests
done
echo
echo "== splits, first 20 per suite"
for n in loguru freezegun flask click more-itertools; do
  echo "-- $n"
  head -20 "$P/$n.log" 2>/dev/null | cut -c1-220
done

#!/usr/bin/env bash
# Run one test tree through the type-gate probe. $1 = log name, $2 = dir to run in, rest = pytest args.
set -uo pipefail
P=/tmp/claude-probe-type-gate-68dc11
name=$1 dir=$2
shift 2
rm -f "$P/$name.log"
cd "$dir" || exit 2
TYPEGATE_LOG="$P/$name.log" PYTHONPATH="$P/plugin" PYTHONDONTWRITEBYTECODE=1 \
  "${PY:-$P/venv/bin/python}" -m pytest -q -p no:cacheprovider -p typegate_probe \
  -o enable_assertion_pass_hook=true "$@" 2>&1 | tail -2
echo "splits: $(cat "$P/$name.log" 2>/dev/null | wc -l)"

#!/usr/bin/env bash
# One venv per suite, each with pytest 9.2.0 and the suite installed from its clone.
set -uo pipefail
P=/tmp/claude-probe-type-gate-68dc11
for name in loguru freezegun flask click more-itertools; do
  v="$P/venvs/$name"
  uv venv -q -p 3.12 "$v"
  extra=()
  case $name in
    loguru) extra=(freezegun pytest-mock colorama) ;;
    freezegun) extra=(python-dateutil) ;;
    flask) extra=(blinker asgiref python-dotenv) ;;
  esac
  VIRTUAL_ENV="$v" uv pip install -q pytest==9.2.0 -e "$P/src/$name" "${extra[@]}" 2>&1 | tail -1
  echo "$name: $("$v/bin/python" -c 'import sys; print(sys.version.split()[0])')"
done
```

</details>

<details><summary>the plugin, <code>plugin/typegate_probe.py</code></summary>

```python
"""Log each `==` / `!=` of an assert where Python's verdict and the type gate's differ.

Run with `-p typegate_probe -o enable_assertion_pass_hook=true`, so pytest hands this hook the
values of passing comparisons too. Writes one JSON line per split to $TYPEGATE_LOG.
shortcut: the reading is taken to be the left side; `assert 1 == x` is read the other way round.
"""

import inspect
import json
import os


def gate_differs(expected: object, reading: object, at: str = "") -> str | None:
    """The 1015 runner's `differs` (rating-1575/forms/main/run.py L1981), with NaN as Python.

    None: equal. "": only a value differs. "N items, not M" / "keys differ": a size differs.
    Anything else: a type differs.
    """
    if type(expected) is bool or type(reading) is bool:
        if type(expected) is not type(reading):
            return f"{at}{type(reading).__name__} is not {type(expected).__name__}"
        return None if expected == reading else ""
    if not isinstance(reading, type(expected)):
        return f"{at}{type(reading).__name__} is not {type(expected).__name__}"
    if isinstance(expected, (list, tuple)):
        if len(reading) != len(expected):
            return f"{at}{len(reading)} items, not {len(expected)}"
        for i, (e, r) in enumerate(zip(expected, reading)):
            if (d := gate_differs(e, r, f"{at}[{i}]: ")) is not None:
                return d
        return None
    if isinstance(expected, dict):
        if set(reading) != set(expected):
            return "keys differ"
        for k in expected:
            if (d := gate_differs(expected[k], reading[k], f"{at}[{k!r}]: ")) is not None:
                return d
        return None
    return None if reading == expected else ""


def type_split(d: str | None) -> bool:
    return d is not None and d != "" and d != "keys differ" and "items, not" not in d


def pytest_assertion_pass(item, lineno, orig, expl):
    """Present only so that pytest builds the explanation, and calls the hook below, on a pass."""


def pytest_assertrepr_compare(config, op, left, right):
    if op not in ("==", "!="):
        return None
    try:
        python = bool(left == right) if op == "==" else bool(left != right)
        d = gate_differs(right, left)
    except Exception:
        return None
    gate = d is None if op == "==" else (d is not None and not type_split(d))
    if gate == python or not (path := os.environ.get("TYPEGATE_LOG")):
        return None
    frame = next(
        (f for f in inspect.stack() if os.path.basename(f.filename).startswith("test")), None
    )
    line = {
        "where": f"{frame.filename}:{frame.lineno}" if frame else "?",
        "op": op,
        "python": python,
        "gate": gate,
        "why": d,
        "left": repr(left)[:120],
        "right": repr(right)[:120],
    }
    with open(path, "a") as out:
        out.write(json.dumps(line) + "\n")
    return None
```

</details>

<details><summary>the control: <code>control/test_control.py</code> and the log that it gave</summary>

```python
"""Control: each test names the split the probe must log, or "none"."""


def test_bool_for_int():  # split: python passes, gate fails
    flag = True
    assert flag == 1


def test_float_for_int():  # split
    half = 2.0
    assert half == 2


def test_ne_bool():  # split: python fails `True != 1`... so this one is xfail-shaped; use != 2
    flag = True
    assert flag != 2  # python holds; gate: bool is not int -> fails -> split


def test_nested():  # split
    rows = [True]
    assert rows == [1]


def test_keys():  # split
    d = {"a": 1}
    assert d.keys() == {"a"}


def test_same_type():  # none
    assert 3 == 3
    assert "a" != "b"
    assert [1, 2] == [1, 2]
```

```text
$ cat control.log
{"where": "/tmp/claude-probe-type-gate-68dc11/control/test_control.py:6", "op": "==", "python": true, "gate": false, "why": "bool is not int", "left": "True", "right": "1"}
{"where": "/tmp/claude-probe-type-gate-68dc11/control/test_control.py:11", "op": "==", "python": true, "gate": false, "why": "float is not int", "left": "2.0", "right": "2"}
{"where": "/tmp/claude-probe-type-gate-68dc11/control/test_control.py:16", "op": "!=", "python": true, "gate": false, "why": "bool is not int", "left": "True", "right": "2"}
{"where": "/tmp/claude-probe-type-gate-68dc11/control/test_control.py:21", "op": "==", "python": true, "gate": false, "why": "[0]: bool is not int", "left": "[True]", "right": "[1]"}
{"where": "/tmp/claude-probe-type-gate-68dc11/control/test_control.py:26", "op": "==", "python": true, "gate": false, "why": "dict_keys is not set", "left": "dict_keys(['a'])", "right": "{'a'}"}
```

</details>

Assisted-by: Claude:claude-opus-5-5
