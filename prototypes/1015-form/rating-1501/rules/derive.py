"""Write the rules and the `cases.py` of each form of the rating.

Both forms start from ../../rating-1493/rules/FORM_top.md, where each case names each input and a
module resets its global state at its top. They differ only in the rule of a case's name. "runs"
keeps it as it is, and runs a `case(…)` under a statement and the last `case(…)` of a name bound
again. "refuses" refuses both, and its `cases.py` turns on `TOP_ONLY` in the runner.
Both forms take ../../rating-1493/rules/examples-top as their examples.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
FORM = (HERE / "../../rating-1493/rules/FORM_top.md").read_text()
CASES = (HERE / "../../rating-1457/rules/cases_none.py").read_text()

RUNS = "- A case that no module name holds (bound again later, built by a loop, never bound), and a case that two names hold, is refused.\n"
REFUSES = """- A case that no module name holds, and a case that two names hold, is refused.
- **Each `case(…)` sits at the top of the module, bound once, to a name of its own.** The runner reads each case from the source, and cannot see whether import binds a `case(…)` under a statement. So it refuses each `case(…)` under an `if`, a `for`, a `while`, a `try`, a `with` or a `match` at the module's level, whether or not import runs it. It also refuses each `case(…)` of a name that the module binds again.
  To run a case only where a condition holds, give it a test of its own under `@skip_if`.
"""

assert FORM.count(RUNS) == 1, "the rule of a case's name moved"
rules = {"runs": FORM, "refuses": FORM.replace(RUNS, REFUSES)}
for name, text in rules.items():
    assert "FORM_" not in text, f"the rules of {name} name a switch"
    (HERE / f"FORM_{name}.md").write_text(text)

assert "TOP_ONLY" not in CASES, "cases_none.py already sets TOP_ONLY"
(HERE / "cases_runs.py").write_text(CASES)
(HERE / "cases_refuses.py").write_text(
    CASES + "\n\n# each case(…) is read from the source: at the top of its module, bound once\nTOP_ONLY = True\n"
)
