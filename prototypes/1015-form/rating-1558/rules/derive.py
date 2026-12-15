"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the rules and the `cases.py` of the rating of a case's lines:
../../rating-1554/forms/sketch/, with the runner at ../../run.py. The rules name the check of a
value by position as `main` names it. The forms differ only in the words of a fixture that is async
or gives a coroutine, of a method of a stock that gives a coroutine, of a key that a fixture does
not take, and of a parameter of a stock that a `use(…)` sets. "where" adds the line of the `def` of
the fixture or the method. "way out" adds what to change. "both" makes the two changes.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
BASE = TOP / "rating-1554/forms/sketch"
CASES = (BASE / "cases.py").read_text()
RUN = (TOP / "run.py").read_text()
RULES = (BASE / "FORM.md").read_text()
assert RULES.count("parameter-by-position") == 2, "moved: the name of the check"
RULES = RULES.replace("parameter-by-position", "value-by-position")

WHERE = [
    (
        'f"{name}, {of}, is async, and',
        'f"{name} at {def_at(factory)}, {of}, is async, and',
    ),
    (
        'f"{name}, {of}, gave {given}, and',
        'f"{name} at {def_at(factory)}, {of}, gave {given}, and',
    ),
    (
        'return f"{name}.{method} gave {given}',
        'return f"{name}.{method} at {def_at(getattr(stock_type, method))} gave {given}',
    ),
]
WAY_OUT = [
    (
        ', and the runner runs no async method yet"',
        ", and the runner runs no async method yet: make {method} "
        "{'do its work with no coroutine' if method in ('discard', 'restore') else 'return the value'}\"",
    ),
    (
        '            faults.append(f"use({name}, …) gives {key}, which is no parameter of {name} {at}")\n',
        "            near = difflib.get_close_matches(key, [p.name for p in params], n=1)\n"
        "            names = ', '.join(p.name for p in params)\n"
        '            way = (\n'
        '                f"did you mean {near[0]}?"\n'
        "                if near\n"
        '                else f"{name} takes {names}"\n'
        "                if params\n"
        '                else f"{name} takes no parameter"\n'
        "            )\n"
        '            faults.append(f"use({name}, …) gives {key}, which is no parameter of {name} {at}: {way}")\n',
    ),
    (
        'f"stock {factory.__qualname__} {at}"',
        'f"stock {factory.__qualname__} {at}: give each value a stock of its own, as a subclass of '
        '{factory.__qualname__}"',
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
