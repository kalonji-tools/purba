"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the form that keeps no default of a test with cases: ../../rating-1457/rules/FORM_none.md
and ../../cases.py with its switch fixed to "none". The rules gain the section on the names of the
checks, and the refusals after the import say which checks a test may suppress. The forms differ
only in the name of the check of a value by position, and in the line of a case that passes its
inputs by position.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
RULES = (TOP / "rating-1457/rules/FORM_none.md").read_text()
RUN = (TOP / "run.py").read_text()
CASES = (TOP / "cases.py").read_text()

SWITCH = """# a test with cases: "stay" keeps each default, which a case may leave out; "none" refuses any
# default, a `= use(…)` or a value, so each case names each input
DEFAULTS = os.environ.get("FORM_DEFAULTS", "stay")
"""

NAMES = """## The names of the checks

- **Seven checks put a name in brackets before their words,** such as `[file-left-in-tree] the case made or changed users.db, which is kept`.

  | name | what broke it | can a test suppress it? |
  |---|---|---|
  | `stock-without-fingerprints` | the fixture of a `Checkpoints` stock subclasses no `Fingerprints` | never |
  | `stock-changed-in-reading` | the reading of a check changed a stock | never |
  | `stock-left-changed` | after `restore`, the stock's fingerprint differs from the one when the case opened it | never |
  | `stock-parameter-set` | a case sets an input of a stock: `case(test_x, db=use(UsersDb, path=…))` | yes |
  | `temporary-directory-left` | the runner cannot remove the case's temporary directory | yes |
  | `file-left-in-tree` | a case made or changed a file in the folder the run starts in | yes |
  | `parameter-by-position` | a case or a `use(…)` gives a value by position: `case(test_lend, use(cat), use(stocked))`, `use(stocked, ("Dune",))` | yes |

  A check that is never suppressed would let an outcome stand on what the runner did not check.
- **A suppression is one comment: `# purba: suppress[<name>] <reason>`,** on its own line directly above the `def` of a test or above its first decorator, with no blank line between. Several can stack, one name each. It covers each case of the test.
- **A suppressed check never changes the outcome of the case.** The case gets the outcome it would get without that check: a value by position goes to the parameter in its place, as in a call. The report shows `⚠ suppressed [<name>] <words>` under the case, and the reason on the line below. The count line adds `· N suppressed`.
- **A suppression with no reason, of a name that no check has, of a check that is never suppressed, or a second one of the same name, refuses the test.**
- **A suppression that suppresses nothing is a project error** when a case of its test ran: `! line 9 suppresses file-left-in-tree, which test_x does not break`. The count line adds `· N project errors`, and the run exits 1.

"""
BEFORE_NAMES = "## Each case runs alone\n"
AFTER_IMPORT = (
    "an input by position, a case with no name or with two, a stage that returns nothing, a case "
    "of a fixture, one fixture's inputs set twice in a case, and an input of a stock set by a case."
)
AFTER_IMPORT_NEW = (
    "a value by position in a case or a `use(…)`, unless the test suppresses "
    "`parameter-by-position`, a case with no name or with two, a stage that returns nothing, a "
    "case of a fixture, one fixture's inputs set twice in a case, and an input of a stock set by a "
    "case, unless the test suppresses `stock-parameter-set`."
)
CASE_LINE = "f\"by position: name {'it' if n == 1 else 'each'}\""
KEYED_LINE = (
    "f\"by position: name {'it' if n == 1 else 'each'}: \"\n"
    "            f\"{', '.join(f'{k}=…' for k in positional)}\""
)

for text, part in ((RULES, BEFORE_NAMES), (RULES, AFTER_IMPORT), (CASES, SWITCH), (RUN, CASE_LINE)):
    assert text.count(part) == 1, f"moved: {part[:40]!r}"
rules = RULES.replace(BEFORE_NAMES, NAMES + BEFORE_NAMES).replace(AFTER_IMPORT, AFTER_IMPORT_NEW)
cases = CASES.replace(SWITCH, 'DEFAULTS = "none"\n')
assert "FORM_DEFAULTS" not in rules, "the rules still name the switch"

forms = {
    "sketch": (rules, RUN),
    "second-name": (
        rules.replace("parameter-by-position", "value-by-position"),
        RUN.replace("parameter-by-position", "value-by-position"),
    ),
    "keyed-case-line": (rules, RUN.replace(CASE_LINE, KEYED_LINE)),
}
for name, (form_rules, run) in forms.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(form_rules)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(cases)
assert "parameter-by-position" not in "".join(forms["second-name"]), "a name was left"
assert forms["keyed-case-line"][1] != RUN, "the line of a case did not change"
