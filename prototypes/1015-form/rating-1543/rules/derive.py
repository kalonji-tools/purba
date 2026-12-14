"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the pick of the rating of where a line tells how to suppress a check:
../../rating-1541/forms/under. The forms differ only in the words that say where the suppression
goes: above its def, above the line where the test starts, or above its first decorator (its def
when it has none). Each form also refuses a file whose `# purba: suppress[…]` sits above no test,
as `main` does, and keeps the same rules sheet.
"""

import pathlib
import re

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1541/forms/under"
RULES, RUN, CASES = ((BASE / f).read_text() for f in ("FORM.md", "run.py", "cases.py"))

HOW = 'HOW = "a test can suppress it above its def: # purba: suppress[{0}] <reason>"\n'
SITE = """SITE: list[ast.FunctionDef] = []  # the test whose lines are being said


def suppress_site(name: str) -> str:
    \"\"\"The line under a check that tells where a test suppresses it.\"\"\"
    assert SITE, "a line names a check before the runner says which test it is"
    node = SITE[-1]
    where = {where}
    return f"a test can suppress it above {{where}}: # purba: suppress[{{name}}] <reason>"
"""
WHERE = {  # node: the test; a test starts at its first decorator
    "its-def": '"its def"',
    "line-n": 'f"line {min([node.lineno, *(d.lineno for d in node.decorator_list)])}"',
    "first-decorator": '"its first decorator" if node.decorator_list else "its def"',
}
SAY = "    text = \"\\n\".join([text] + [at + HOW.format(n) for n in suppressible(text)])\n"
HEADER = '        queue.append(("say", f" {shape.name}  ({rel(shape.file)}:{shape.node.lineno}){whose}"))\n'
LOOP = """    for kind_, item in queue:
        if kind_ == "say":
            say(item)
            continue
"""
LOADED = "    sys.path.insert(0, str(path.resolve().parent))\n    JOBS[1:] ="
RUN_FILE = "\ndef run_file(path: Path, tally: Tally) -> None:\n"
ABOVE_NO_TEST = '''
def above_no_test(path: Path) -> list[str]:
    """Each `# purba: suppress[…]` that sits above no test: a fault of the module, which blocks
    each of its tests. A comment reaches the `def` below it, at its first decorator, through
    comment lines only; a test is a `def test…` of the module."""
    import io
    import tokenize

    text = path.read_text()
    comments = [
        (t.start[0], not t.line[: t.start[1]].strip(), t.string)
        for t in tokenize.generate_tokens(io.StringIO(text).readline)
        if t.type == tokenize.COMMENT
    ]
    own = {line for line, alone, _ in comments if alone}
    tree = ast.parse(text)
    tests = {
        id(s)
        for s in tree.body
        if isinstance(s, (ast.FunctionDef, ast.AsyncFunctionDef)) and s.name.startswith("test")
    }
    defs = [
        (min([d.lineno, *(x.lineno for x in d.decorator_list)]), d)
        for d in ast.walk(tree)
        if isinstance(d, (ast.FunctionDef, ast.AsyncFunctionDef))
    ]
    faults = []
    for line, alone, comment in comments:
        if not SUPPRESS.fullmatch(comment.strip()):
            continue
        below = next(
            (d for top, d in defs if alone and top > line and own.issuperset(range(line + 1, top))),
            None,
        )
        if below is None:
            faults.append(f"line {line} suppresses above no test")
        elif id(below) not in tests:
            faults.append(f"line {line} suppresses above {below.name}, which is no test")
    return faults

'''
REFUSE = """    if misplaced := above_no_test(path):
        say(f"── {rel(path)}\\n   ! the file is refused: {'; '.join(misplaced)}\\n     so none of its tests runs")
        record(real, None, None, "file refused", misplaced)
        tally.files += 1
        return
"""
RULE = "- **A suppression with no reason, of a name that no check has, of a check that is never suppressed, or a second one of the same name, refuses the test.**\n"
FILE_RULE = (
    "- **A `# purba: suppress[…]` above no test refuses the file,** and none of its tests runs: "
    "`! the file is refused: line 4 suppresses above no test`.\n"
)

for text, part in ((RUN, HOW), (RUN, SAY), (RUN, HEADER), (RUN, LOOP), (RUN, LOADED), (RUN, RUN_FILE), (RULES, RULE)):
    assert text.count(part) == 1, f"moved: {part[:40]!r}"
for new in ("SITE", "suppress_site", "above_no_test", "misplaced"):  # a new name must shadow none of the runner's
    assert not re.search(rf"\b{new}\b", RUN), f"the runner already names {new}"
run = (
    RUN.replace(SAY, SAY.replace("HOW.format(n)", "suppress_site(n)"))
    .replace(HEADER, '        queue.append(("site", shape.node))\n' + HEADER)
    .replace(LOOP, LOOP + '        if kind_ == "site":\n            SITE[:] = [item]\n            continue\n')
    .replace(LOADED, REFUSE + LOADED)
    .replace(RUN_FILE, ABOVE_NO_TEST + RUN_FILE)
)
rules = RULES.replace(RULE, RULE + FILE_RULE)
for name, where in WHERE.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(rules)
    (out / "run.py").write_text(run.replace(HOW, SITE.format(where=where)))
    (out / "cases.py").write_text(CASES)
