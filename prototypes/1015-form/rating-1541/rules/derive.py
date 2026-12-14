"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the pick of the rating of a value by position: ../../rating-1526/forms/keyed-case-line
with the name `value-by-position`. The forms differ only in where a line tells how a test can
suppress a check of the practice tier: nowhere, at the end of the line, on a line under it, or once
in a run under the count line. Each form keeps the same rules sheet.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1526/forms/keyed-case-line"
NAME = ("parameter-by-position", "value-by-position")
RULES, RUN, CASES = ((BASE / f).read_text().replace(*NAME) for f in ("FORM.md", "run.py", "cases.py"))

SAY = '''def say(text: str) -> None:
    OUT.write(text + "\\n")
'''
WORDS = '''# a line that names a check that a test may suppress
HOW = "a test can suppress it above its def: # purba: suppress[{0}] <reason>"
NAMED_HERE = re.compile(r"(?<![\\w-])\\[([a-z-]+)\\]")
TOLD: list[str] = []  # each such check that a printed line named, in order


def suppressible(text: str) -> list[str]:
    """Each check that a test may suppress and the line names in brackets, once; none on a warning."""
    if "\\u26a0 suppressed" in text:
        return []
    return list(dict.fromkeys(n for n in NAMED_HERE.findall(text) if n in PRACTICE))


'''
FORMS = {
    "none": SAY,
    "end": '''def say(text: str) -> None:
    text += "".join("; " + HOW.format(n) for n in suppressible(text))
    OUT.write(text + "\\n")
''',
    "under": '''def say(text: str) -> None:
    i = text.find("[")  # the text may hold the line of the case above the line of the check
    at = " " * (i - text.rfind("\\n", 0, i) - 1)
    text = "\\n".join([text] + [at + HOW.format(n) for n in suppressible(text)])
    OUT.write(text + "\\n")
''',
    "once": '''def say(text: str) -> None:
    TOLD.extend(n for n in suppressible(text) if n not in TOLD)
    OUT.write(text + "\\n")
''',
}
COUNT = '''        f"   ({tally.checks} checks held) · seed {SEED[0]}{slowest}"
    )
'''
ONCE = (
    COUNT
    + '''    if TOLD:  # the run names each such check once, under the count line
        names = " ".join(f"[{n}]" for n in TOLD)
        OUT.write(f"a test can suppress {names} above its def: # purba: suppress[<name>] <reason>\\n")
'''
)

for text, part in ((RUN, SAY), (RUN, COUNT), (RUN, "\nimport re\n")):
    assert text.count(part) == 1, f"moved: {part[:40]!r}"
assert "parameter-by-position" not in RULES + RUN + CASES, "a name was left"
for new in ("HOW", "TOLD", "NAMED_HERE", "suppressible"):  # a new name must shadow none of the runner's
    assert not __import__("re").search(rf"\b{new}\b", RUN), f"the runner already names {new}"
for name, say in FORMS.items():
    run = RUN.replace(SAY, WORDS + say)
    if name == "once":
        run = run.replace(COUNT, ONCE)
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
