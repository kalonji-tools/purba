"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the sketch form of the rating of a value by position: ../../rating-1526/forms/sketch/,
with the runner at ../../run.py. The rules gain a fixture that yields, and an undo that raises. The
forms differ only in the words of three lines: a fixture that yields, and a discard, a restore or
a fingerprint after restore that raises.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
BASE = TOP / "rating-1526/forms/sketch"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (TOP / "run.py").read_text()

FIXTURES_END = (
    "- **A case may pick another fixture for an input:** `case(test_lend, library=use(empty))`. "
    "Only that input changes; a fixture that uses `stocked` keeps it.\n"
)
FIXTURES_NEW = FIXTURES_END + (
    "- **A fixture returns its value.** A fixture whose function yields is refused before its "
    "case, because the runner runs nothing after a `yield`. A setup that needs a step after the "
    "case is a stock.\n"
)
STOCKS_END = (
    "- A fingerprint reads what `restore` must put back, such as the rows of a database. The bytes "
    "of a SQLite file change at each commit, even when no row changes.\n"
)
STOCKS_NEW = STOCKS_END + (
    "- **A `discard`, a `restore`, or a fingerprint after `restore`, that raises is a project error "
    "of the case** (`⚠`), and the case keeps its verdict. The runner still takes the fingerprint "
    "after a `restore` that raised, and still undoes each other stock. A fingerprint that raises "
    "after `restore` also blocks each later case that takes the stock. The count line adds "
    "`· N project errors`, and the run exits 1.\n"
)
BEFORE_RUN = "a factory parameter with no default, a cycle of fixtures,"
BEFORE_RUN_NEW = (
    "a factory parameter with no default, a cycle of fixtures, a fixture whose function yields,"
)

YIELDS = (
    'f"{fixture}, the fixture of {name}{through}, yields, and the runner runs nothing after a '
    'yield: "'
)
YIELDS_AT = (
    'f"{fixture}, the fixture of {name}{through}, yields at {first_yield(factory)}, and the "\n'
    '        f"runner runs nothing after a yield: "'
)
WAY_OUT = 'f"return the value, or make {fixture} the fixture of a stock"'
WAY_OUT_BASES = (
    'f"return the value, or make {fixture} a class of Samples and Fingerprints, with the rest in "\n'
    '        "discard"'
)
UNDO = 'f"{error}{after}",'
UNDO_AT = 'f"{error}{after}\\n           {raised_in(error)}",'

for text, part in (
    (RULES, FIXTURES_END),
    (RULES, STOCKS_END),
    (RULES, BEFORE_RUN),
    (RUN, YIELDS),
    (RUN, WAY_OUT),
    (RUN, UNDO),
):
    assert text.count(part) == 1, f"moved: {part[:40]!r}"
rules = (
    RULES.replace(FIXTURES_END, FIXTURES_NEW)
    .replace(STOCKS_END, STOCKS_NEW)
    .replace(BEFORE_RUN, BEFORE_RUN_NEW)
)

forms = {
    "sketch": RUN,
    "where": RUN.replace(YIELDS, YIELDS_AT).replace(UNDO, UNDO_AT),
    "bases": RUN.replace(WAY_OUT, WAY_OUT_BASES),
}
for name, run in forms.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(rules)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
