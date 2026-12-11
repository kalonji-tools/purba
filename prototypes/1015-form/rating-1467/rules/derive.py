"""Write the rules and the `cases.py` of each form of the rating, from ../../FORM.md and ../../cases.py.

Both forms keep no default on a test with cases. They differ in the words of two refusals: "nested"
puts them under the test, "flat" gives each one line that names the test. Each `cases.py` fixes both
switches.
"""

import pathlib
import sys

HERE = pathlib.Path(__file__).parent
FORM = (HERE / "../../FORM.md").read_text()
CASES = (HERE / "../../cases.py").read_text()
START = "- **A case is `name = case(test, input=…, …)` at module level, named by its variable.**"
END = '  few = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))\n  ```\n'
REPORT = "- `✓` a check held · `✗` a check failed · `!` refused · `⊘` blocked · `↺` ran by replay · `○` skipped · `⚠` a report, which never changes the verdict.\n"

NONE = """- **A case is `name = case(test, input=…, …)` at module level, named by its variable.** Each input is named.

  ```python
  ann = case(test_join, name="ann")
  bob = case(test_join, name="bob")
  ```

- **A test with cases has no default, and each case names each input.** The runner refuses a test with cases that keeps a default, a `= use(…)` or a value, before any of its cases runs. A type checker flags a case that leaves an input out. A test with no case keeps its defaults.

  ```python
  def test_lend(member: Member, library: Library) -> None: ...

  few = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))
  ```
"""

FLAT = """- **A test with cases that keeps a default, and a case with the inputs of an earlier case of its test, each print one line that names the test:** `tests/test_lend.py::test_lend project error: [<name>] <words>`. Each such line counts as a project error, and not as a case.
"""

SWITCHES = """# a test with cases: "stay" keeps each default, which a case may leave out; "none" refuses any
# default, a `= use(…)` or a value, so each case names each input
DEFAULTS = os.environ.get("FORM_DEFAULTS", "stay")
# the words of a refused default or a case with the inputs of an earlier one: "nested" under the
# test, or "flat", one line that names the test
LINES = os.environ.get("FORM_LINES", "nested")
"""

i, j = FORM.index(START), FORM.index(END) + len(END)
assert FORM.count(START) == 1 and FORM.count(END) == 1, "the block of the cases moved in FORM.md"
assert FORM.count(REPORT) == 1, "the key of the report moved in FORM.md"
assert CASES.count(SWITCHES) == 1, "the switches moved in cases.py"
for name in ("nested", "flat"):
    out = FORM[:i] + NONE + FORM[j:]
    if name == "flat":
        out = out.replace(REPORT, REPORT + FLAT)
    assert "FORM_" not in out, f"the rules of {name} still name a switch"
    (HERE / f"FORM_{name}.md").write_text(out)
    fixed = f'DEFAULTS = "none"\nLINES = "{name}"\n'
    (HERE / f"cases_{name}.py").write_text(CASES.replace(SWITCHES, fixed))
sys.exit(0)
