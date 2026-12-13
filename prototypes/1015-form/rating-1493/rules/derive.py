"""Write the rules of each form of the rating, and the examples of the form with no `@before`.

The rules start from ../../rating-1457/rules/FORM_none.md, where each case names each input, and
differ only in how a module resets a global state. Both forms run with
../../rating-1457/rules/cases_none.py and the runner as they are.
"""

import pathlib
import shutil

HERE = pathlib.Path(__file__).parent
FORM = (HERE / "../../rating-1457/rules/FORM_none.md").read_text()

BEFORE = """- **`@before(fn)` on a test runs `fn()` at the start of each of its cases,** after the stages it takes and before its fixtures. Several run top to bottom. Use it to reset global state; nothing runs after a case, as its process ends.

  ```python
  @before(reset_logger)
  def test_format(sink: Sink = use(Sink)) -> None: ...
  ```
"""
TOP = """- **A reset of the global state that the module's import left sits at the top of the module, as a call after the imports.** The runner imports a module once, and runs each case in a process of its own, forked after that import, so each case starts from the reset. Nothing runs after a case, as its process ends. A reset that only some tests need is a fixture that each of those tests names.

  ```python
  reset_logger()


  def test_format(sink: Sink = use(Sink)) -> None: ...
  ```
"""
DECORATORS = "a decorator other than `@before`, `@skip` and `@skip_if`,"
IMPORTS = "`use`, `before`, `skip` and `skip_if` from `cases.py`"

assert FORM.count(BEFORE) == 1, "the @before item moved"
assert FORM.count(DECORATORS) == 1, "the list of what the runner refuses from the code moved"
assert FORM.count(IMPORTS) == 1, "the list of what a tester imports moved"
rules = {
    "before": FORM,
    "top": FORM.replace(BEFORE, TOP)
    .replace(DECORATORS, "a decorator other than `@skip` and `@skip_if`,")
    .replace(IMPORTS, "`use`, `skip` and `skip_if` from `cases.py`"),
}
assert "`before`" not in rules["top"], "the rules of top still name before"
assert "@before" not in rules["top"], "the rules of top still name @before"
for name, text in rules.items():
    assert "FORM_" not in text, f"the rules of {name} name a switch"
    (HERE / f"FORM_{name}.md").write_text(text)

# The examples of "top": test_give_back no longer drops the notice that an earlier stage sent, as
# no reset runs between a stage and the test, so it checks the last notice.
NONE = HERE / "../../rating-1457/rules/examples-none"
TOPX = HERE / "examples-top"
shutil.rmtree(TOPX, ignore_errors=True)
shutil.copytree(NONE, TOPX)
loans = (TOPX / "tests/test_loans.py").read_text()
edits = [
    ("from cases import before, case, raises, use\n", "from cases import case, raises, use\n"),
    ("@before(clear_notices)\n", ""),
    (
        "from lending import Closed, Loan, Member, NotOnShelf, clear_notices, notices\n",
        "from lending import Closed, Loan, Member, NotOnShelf, notices\n",
    ),
    (
        '    """Three stages up: the book comes back nine days late. `@before` drops the notice of the loan,\n    which an earlier stage sent."""',
        '    """Three stages up: the book comes back nine days late. The last notice is the fine; an earlier\n    stage sent the notice of the loan."""',
    ),
    ("    assert notices() == [notice]\n", "    assert notices()[-1] == notice\n"),
]
for old, new in edits:
    assert loans.count(old) == 1, f"the examples moved: {old[:40]!r}"
    loans = loans.replace(old, new)
assert "before" not in loans, "test_loans.py of top still names before"
(TOPX / "tests/test_loans.py").write_text(loans)
