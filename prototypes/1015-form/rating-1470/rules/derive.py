"""Write the rules and the `cases.py` of each form of the rating.

The rules start from ../../rating-1457/rules/FORM_none.md, where each case names each input, and
differ only in where a stage sits. Each `cases.py` fixes its switches.
"""

import pathlib
import shutil

HERE = pathlib.Path(__file__).parent
FORM = (HERE / "../../rating-1457/rules/FORM_none.md").read_text()
CASES = (HERE / "../../cases.py").read_text()

ANY = (
    "- **A stage may come from another test module:** `from test_members import ann`. The runner "
    "loads that module as it loads a test module, and runs the stage with every rule.\n"
)
ONE = (
    "- **A pipeline sits in one module: each stage that a test takes, and each case of a test, "
    "sits in the module of that test.** To start a test from a stage, write the test beside the "
    "stage. The runner refuses a case of a test of another module, and a case that takes a stage "
    "of another module, as an input, as its product or through a fixture. A refused stage blocks "
    "each later stage.\n"
)
AFTER = "a stage that returns nothing, a case of a fixture,"
SWITCH = """# a test with cases: "stay" keeps each default, which a case may leave out; "none" refuses any
# default, a `= use(…)` or a value, so each case names each input
DEFAULTS = os.environ.get("FORM_DEFAULTS", "stay")
# where a stage sits: "any" lets a test take a stage of another module; "one" keeps each pipeline
# in one module, and refuses a case or a stage of another module
PIPELINE = os.environ.get("FORM_PIPELINE", "any")
"""

assert FORM.count(ANY) == 1, "the bullet of a stage of another module moved"
assert FORM.count(AFTER) == 1, "the list of what the runner refuses after the import moved"
assert CASES.count(SWITCH) == 1, "the switches moved in cases.py"
rules = {
    "any": FORM,
    "one": FORM.replace(ANY, ONE).replace(
        AFTER, AFTER + " a case of a test of another module, a case that takes a stage of another"
        " module,"
    ),
}
for name, text in rules.items():
    assert "FORM_" not in text, f"the rules of {name} name a switch"
    (HERE / f"FORM_{name}.md").write_text(text)
    (HERE / f"cases_{name}.py").write_text(
        CASES.replace(SWITCH, f'DEFAULTS = "none"\nPIPELINE = "{name}"\n')
    )

# The examples of "one": the pipeline of test_loans.py joins test_members.py, as test_library.py.
NONE = HERE / "../../rating-1457/rules/examples-none"
ONE = HERE / "examples-one"
shutil.rmtree(ONE, ignore_errors=True)
shutil.copytree(NONE, ONE)
members = (ONE / "tests/test_members.py").read_text()
loans = (ONE / "tests/test_loans.py").read_text()
SPLIT = "from test_members import ann, bob\n"
edits = [
    (
        members,
        '"""Joining the library. Fixtures build the library and a member; a stage hands a member to later\ntests."""',
        '"""Joining the library and lending from it. Fixtures build the library and a member; a pipeline\nof stages runs from a member to a book given back late. Each stage checks its own step, and later\ntests start from it."""',
    ),
    (members, "from cases import case, use\n", "from cases import before, case, raises, use\n"),
    (
        members,
        "from lending import Library, Member\n",
        "from lending import Closed, Library, Loan, Member, NotOnShelf, clear_notices, notices\n",
    ),
    (loans, '"""A stage on a stage of another module: ann borrows a book."""', '"""A stage on a stage: ann borrows a book."""'),
]
for text, old, _ in edits:
    assert text.count(old) == 1, f"the examples moved: {old[:40]!r}"
assert loans.count(SPLIT) == 1, "test_loans.py no longer imports ann and bob"
for _, old, new in edits[:3]:
    members = members.replace(old, new)
loans = loans.replace(edits[3][1], edits[3][2])
(ONE / "tests/test_library.py").write_text(members.rstrip("\n") + "\n" + loans.split(SPLIT)[1])
(ONE / "tests/test_members.py").unlink()
(ONE / "tests/test_loans.py").unlink()
