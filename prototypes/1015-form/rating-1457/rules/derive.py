"""Write the rules and the `cases.py` of each form of the rating, from ../../FORM.md and ../../cases.py.

The rules differ only in the first two bullets of "## Cases"; each `cases.py` fixes its switch.
"""

import pathlib
import sys

HERE = pathlib.Path(__file__).parent
FORM = (HERE / "../../FORM.md").read_text()
START = "- **A case is `name = case(test, input=…, …)` at module level, named by its variable.**"
END = '  few = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))\n  ```\n'

STAY = """- **A case is `name = case(test, input=…, …)` at module level, named by its variable.** Each input is named.

  ```python
  ann = case(test_join, name="ann")
  bob = case(test_join, name="bob")
  ```

- **A test with cases keeps its defaults, and a case may leave out an input that has a default.** The case then takes the default, a `= use(…)` or a value. A test with no case keeps its defaults too.

  ```python
  def test_lend(member: Member = use(cat), library: Library = use(stocked)) -> None: ...

  few = case(test_lend, library=use(stocked, books=("Dune",)))  # member is use(cat)
  ```
"""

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

CASES = (HERE / "../../cases.py").read_text()
SWITCH = """# a test with cases: "stay" keeps each default, which a case may leave out; "none" refuses any
# default, a `= use(…)` or a value, so each case names each input
DEFAULTS = os.environ.get("FORM_DEFAULTS", "stay")
"""

i, j = FORM.index(START), FORM.index(END) + len(END)
assert FORM.count(START) == 1 and FORM.count(END) == 1, "the block of the cases moved in FORM.md"
assert CASES.count(SWITCH) == 1, "the switch moved in cases.py"
for name, text in (("stay", STAY), ("none", NONE)):
    out = FORM[:i] + text + FORM[j:]
    assert "FORM_DEFAULTS" not in out, f"the rules of {name} still name the switch"
    (HERE / f"FORM_{name}.md").write_text(out)
    (HERE / f"cases_{name}.py").write_text(CASES.replace(SWITCH, f'DEFAULTS = "{name}"\n'))
sys.exit(0)
