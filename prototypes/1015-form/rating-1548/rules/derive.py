"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the rules and the `cases.py` of the rating of the line of a fixture that yields:
../../rating-1534/forms/sketch/, with the runner at ../../run.py. The forms differ only in the
words of three lines: a parameter of a fixture with no default, a cycle of fixtures, and a fixture
or a method of a stock that raises as the case builds its inputs. "where" adds where each sits, and
"way out" adds what to change; "both" adds the two.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
BASE = TOP / "rating-1534/forms/sketch"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (TOP / "run.py").read_text()

NO_DEFAULT = 'f"the parameter {p.name} of {name_of(factory)} has no default, "'
NO_DEFAULT_AT = 'f"the parameter {p.name} of {name_of(factory)} at {def_at(factory)} has no default, "'
CANNOT_SEE = '"and the runner cannot see which fixture builds it"'
CANNOT_SEE_OUT = (
    '"and the runner cannot see which fixture builds it: "\n'
    '                f"give {p.name} a default, `{p.name}{written_annotation(factory, p.name)} = '
    'use(…)`, or a value"'
)
CYCLE = "name_of(f) for f, _ in zip(loop, reach, strict=True)"
CYCLE_AT = "name_of(f) + use_at(u) for f, u in zip(loop, reach, strict=True)"
CYCLE_LINE = """return [f"a cycle of fixtures: {' → '.join(shown)}"]"""
CYCLE_LINE_OUT = """return [f"a cycle of fixtures: {' → '.join(shown)}: drop one use(…) of it"]"""
RAISED = 'why=f"project error: {raised.what} raised {one_line(raised.error)}",'
RAISED_AT = (
    'why=f"project error: {raised.what} raised {one_line(raised.error)}"\n'
    "                f\"\\n{' ' * 21}{raised_in(raised.error)}\","
)

for part in (NO_DEFAULT, CANNOT_SEE, CYCLE, CYCLE_LINE, RAISED):
    assert RUN.count(part) == 1, f"moved: {part[:40]!r}"


def where(run: str) -> str:
    return run.replace(NO_DEFAULT, NO_DEFAULT_AT).replace(CYCLE, CYCLE_AT).replace(RAISED, RAISED_AT)


def way_out(run: str) -> str:
    return run.replace(CANNOT_SEE, CANNOT_SEE_OUT).replace(CYCLE_LINE, CYCLE_LINE_OUT)


forms = {
    "sketch": RUN,
    "where": where(RUN),
    "way-out": way_out(RUN),
    "both": way_out(where(RUN)),
}
for name, run in forms.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
