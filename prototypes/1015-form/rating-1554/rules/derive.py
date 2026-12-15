"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the rules and the `cases.py` of the rating of a stock's lines:
../../rating-1551/forms/sketch/, with the runner at ../../run.py. The forms differ only in the
words of the lines of a case that leaves out an input, unpacks its inputs, gives a key that its
test does not take, or is a case of a test of another module. "where" adds the line of the name
that binds the case. "way out" adds what to change. "both" makes the two changes.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
BASE = TOP / "rating-1551/forms/sketch"
CASES = (BASE / "cases.py").read_text()
RUN = (TOP / "run.py").read_text()
NAMELESS = (
    "- A case that no module name holds (bound again later, built by a loop, never bound), and a "
    "case that two names hold, is refused.\n"
)
RULES = (BASE / "FORM.md").read_text()
assert RULES.count(NAMELESS) == 1, "moved: the rule of a case with no name"
RULES = RULES.replace(
    NAMELESS,
    NAMELESS + "- A case sits in the module of its test. The runner refuses a `case(…)` of a test "
    "that another module defines.\n",
)

WHERE = [
    ("    who = label\n", '    who = f"{label} (line {case.line})"\n'),
    (
        "                who = names[id(c)]\n",
        '                who = f"{names[id(c)]} (line {c.line})"\n',
    ),
]
WAY_OUT = [
    (
        'an input of {shape.name} with no default")',
        'an input of {shape.name} with no default: give {name}=… in {label}")',
    ),
    (
        '                faults.append(f"{who} gives {key}, which is no input of {shape.name}")\n',
        "                near = difflib.get_close_matches(key, list(params), n=1)\n"
        '                way = f"did you mean {near[0]}?" if near else '
        "f\"{shape.name} takes {', '.join(params)}\"\n"
        '                faults.append(f"{who} gives {key}, which is no input of {shape.name}: '
        '{way}")\n',
    ),
]


def swap(run: str, pairs: list[tuple[str, str]]) -> str:
    for old, new in pairs:
        assert run.count(old) == 1, f"moved: {old[:40]!r}"
        run = run.replace(old, new)
    return run


forms = {
    "sketch": RUN,
    "where": swap(RUN, WHERE),
    "way-out": swap(RUN, WAY_OUT),
    "both": swap(swap(RUN, WAY_OUT), WHERE),
}
for name, run in forms.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
