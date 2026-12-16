"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "python" that the person picked in the rating of a line with the suggestion:
../../rating-1561/forms/python/. The versions differ only in `undo_raised`, the line of a stock's
`discard`, `restore` or fingerprint after `restore` that raised. Each prints the frame of the raise
on a line under it, as the person picked in the rating of the undo lines. "bare" adds nothing else.
"main" adds Python's suggestion after the text of the exception, before ` after restore`, and each
line of each note under the line, above the frame. "end" is "main" with the suggestion at the end of
the line, after ` after restore`.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1561/forms/python"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()

HEAD = '        why=f"project error: {stock_type.__name__}.{method} raised {type(error).__name__}: "\n'
WHY = HEAD + '        f"{error}{after}",\n'
# 11 spaces: the frame of the rating of the undo lines, under "     ⚠ project error: …"
UNDER = '\n        + "".join(f"\\n{\' \' * 11}{line}" for line in [*notes_of(error), raised_in(error)]),\n'

assert RUN.count(WHY) == 1, "moved: the line of undo_raised"
for name in ("suggestion", "notes_of", "raised_in"):
    assert f"\ndef {name}(" in RUN, f"the runner lacks {name}"

versions = {
    "bare": HEAD + "        f\"{error}{after}\\n{' ' * 11}{raised_in(error)}\",\n",
    "main": HEAD + '        f"{error}{suggestion(error)}{after}"' + UNDER,
    "end": HEAD + '        f"{error}{after}{suggestion(error)}"' + UNDER,
}
for name, why in versions.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(RUN.replace(WHY, why))
    (out / "cases.py").write_text(CASES)
