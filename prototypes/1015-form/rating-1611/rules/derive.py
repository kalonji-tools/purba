"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "main" that the person picked in the rating of the undo line with the
suggestion: ../../rating-1575/forms/main/. Both versions compare by Python's own operator, and show
a failure as `main` does: the `expected` line names the rule of the operator, and a value shows its
class only when the two texts are the same. So neither prints the base's `why` line of a failed
comparison, such as `they differ from character 3`. "python" adds nothing else. "bool" also fails an `==`
that Python holds, when a bool meets a value that is not a bool, at any depth of a list, a tuple or
a dict, and its `why` line names the item and the two classes.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1575/forms/main"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:60]!r}"
    return text.replace(old, new)


VERDICT = (
    "    if check.op is ast.Eq:\n"
    "        return differs(expected, reading)\n"
    "    if check.op is ast.NotEq:\n"
    '        return None if differs(expected, reading) is not None else "they are equal"\n'
    "    assert check.op is not None\n"
    "    symbol, holds = OPS[check.op]\n"
    '    return None if holds(left, right) else f"`{short(left)} {symbol} {short(right)}` does not hold"\n'
)
PYTHON_VERDICT = (
    "    assert check.op is not None\n"
    '    return None if OPS[check.op][1](left, right) else ""\n'
)
BOOL_VERDICT = (
    "    assert check.op is not None\n"
    "    if not OPS[check.op][1](left, right):\n"
    '        return ""\n'
    "    if check.op is ast.Eq:\n"
    "        return bool_split(expected, reading)\n"
    "    return None\n"
)
BOOL_SPLIT = '''def bool_split(expected: object, reading: object, at: str = "") -> str | None:
    """Why an `==` that Python holds fails: a bool meets a value that is not a bool, here or at the
    same item of a list, a tuple or a dict. None when no bool meets another type."""
    if (type(expected) is bool) != (type(reading) is bool):
        return f"{at}{a(kind(reading))} is not {a(kind(expected))}"
    if isinstance(expected, (list, tuple)) and isinstance(reading, (list, tuple)):
        for i, (e, r) in enumerate(zip(expected, reading)):
            if (d := bool_split(e, r, f"{at}[{i}]: ")) is not None:
                return d
    if isinstance(expected, dict) and isinstance(reading, dict):
        for k in expected:
            if k in reading and (d := bool_split(expected[k], reading[k], f"{at}[{k!r}]: ")):
                return d
    return None


'''
VERDICT_HEAD = "def verdict(check: Check"

EXPECTED = '    return f"{short(expected)} ({kind(expected)})"\n'
RULE_TEXT = '''    return rule_text(check, expected)


FLIP = {"<": ">", "<=": ">=", ">": "<", ">=": "<="}


def rule_text(check: Check, expected: object) -> str:
    """The `expected` line of a comparison, as `main` names it: the rule of the operator, from the
    side of the reading."""
    assert check.op is not None
    symbol = OPS[check.op][0]
    if not check.reading_left and check.op in (ast.In, ast.NotIn):  # `"z" in got`
        return f"{'not ' if check.op is ast.NotIn else ''}to contain {short(expected)}"
    if not check.reading_left:
        symbol = FLIP.get(symbol, symbol)
    return short(expected) if symbol == "==" else f"{symbol} {short(expected)}"
'''

RESULT = (
    '    if not why and check.form == "compare" and short(expected) == short(reading):\n'
    '        why = f"same text, types {kind(expected)} and {kind(reading)}"\n'
    "    return dict(\n"
    "        check=check.label,\n"
    "        line=check.line,\n"
    '        status="fail",\n'
    "        asks=asks,\n"
    "        expected=expected_text(check, expected),\n"
    '        reading=f"{short(reading)} ({kind(reading)})",\n'
    "        why=why,\n"
    "    )\n"
)
MAIN_RESULT = (
    '    same = check.form == "compare" and short(expected) == short(reading)\n'
    "    return dict(\n"
    "        check=check.label,\n"
    "        line=check.line,\n"
    '        status="fail",\n'
    "        asks=asks,\n"
    '        expected=expected_text(check, expected) + (f" ({kind(expected)})" if same else ""),\n'
    "        reading=short(reading)\n"
    '        + (f" ({kind(reading)})" if same or check.form == "isinstance" else ""),\n'
    "        why=why,\n"
    "    )\n"
)

RULE = (
    "- `==` compares by type, then by value: the reading must be an instance of the expected "
    "value's type, `True` is never `1`, and `1.0` is never `1`. Lists, tuples and dicts are compared "
    "item by item.\n"
)
RULES_OF = {
    "python": "- `==` and `!=` compare as Python does: `True == 1` holds, and `1.0 == 1` holds.\n",
    "bool": (
        "- `==` and `!=` compare as Python does, but a bool is never a number: `True == 1` fails, "
        "and so does `[True] == [1]`, at each item of a list, a tuple or a dict. `1.0 == 1` holds. "
        "`True != 1` fails too, as in Python.\n"
    ),
}

common = once(RUN, VERDICT, "{verdict}")
common = once(common, EXPECTED, RULE_TEXT)
common = once(common, RESULT, MAIN_RESULT)
versions = {
    "python": common.replace("{verdict}", PYTHON_VERDICT),
    "bool": once(common.replace("{verdict}", BOOL_VERDICT), VERDICT_HEAD, BOOL_SPLIT + VERDICT_HEAD),
}
for name, run in versions.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(once(RULES, RULE, RULES_OF[name]))
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
