"""Write the rules of each form of the rating, or print the runner of one form.

    python derive.py              write FORM_<form>.md for each form
    python derive.py run <form>   print ../../run.py with the lines of <form> in place

The rules start from ../../rating-1493/rules/FORM_top.md, and differ only in the lines under the
project error of a file whose import raised. load_<form>.py holds those lines, and takes the place
of the block between the LOAD LINES marks of the runner.
"""

import pathlib
import sys

HERE = pathlib.Path(__file__).parent
FORMS = ("none", "innermost", "module", "both")
COUNT = "- The run ends with a count,"
HEAD = """- **A file whose import raised runs none of its tests.** The report names the file's project error, then each of its tests as blocked.{under} Here `tests/test_db.py` imports `helpers` at its line 1, `connect()` at `tests/helpers.py:5` runs at that import, and `tests/helpers.py:2` raises:

  ```text
  ── tests/test_db.py
     tests/test_db.py project error: KeyError: 'db'
"""
TAIL = """     tests/test_db.py::test_ann blocked: tests/test_db.py did not load
  ```
"""
UNDER = {
    "none": ("", ""),
    "innermost": (
        " Under the project error, a line names the innermost frame of the raise outside Python's standard library, and `<module>()` for a raise at the top of a module. Its path is relative to the folder of the run, or absolute outside it.",
        "         raised in connect() at tests/helpers.py:2\n",
    ),
    "module": (
        " Under the project error, a line names the line at the top of the file that ran when the raise came.",
        "         at tests/test_db.py:1\n",
    ),
    "both": (
        " Under the project error, a line names the line at the top of the file that ran when the raise came. When the raise came from another frame, a second line names the innermost frame of the raise outside Python's standard library, and `<module>()` for a raise at the top of a module. Its path is relative to the folder of the run, or absolute outside it.",
        "         at tests/test_db.py:1\n         raised in connect() at tests/helpers.py:2\n",
    ),
}


def runner(form: str) -> str:
    run = (HERE / "../../run.py").read_text()
    start, end = "# ── LOAD LINES ──\n", "# ── END LOAD LINES ──\n"
    assert run.count(start) == 1 and run.count(end) == 1, "the marks of the load lines moved"
    before, rest = run.split(start)
    _, after = rest.split(end)
    return before + (HERE / f"load_{form}.py").read_text() + after


if sys.argv[1:2] == ["run"]:
    sys.stdout.write(runner(sys.argv[2]))
    sys.exit(0)

TOP = (HERE / "../../rating-1493/rules/FORM_top.md").read_text()
assert TOP.count(COUNT) == 1, "the count item moved"
for form, (under, lines) in UNDER.items():
    text = TOP.replace(COUNT, HEAD.format(under=under) + lines + TAIL + COUNT)
    assert "FORM_" not in text and "load_" not in text, f"the rules of {form} name a switch"
    (HERE / f"FORM_{form}.md").write_text(text)
