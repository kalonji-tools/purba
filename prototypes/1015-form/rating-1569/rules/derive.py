"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "says add" of the rating of the line of a key given to a test that takes no
input: ../../rating-1566/forms/says-add/. In each version, `*args` and `**kwargs` take nothing that
a case gives, also when the test runs, and the rules say so. The versions differ only in the end of
the line of a key that a case gives to a test that takes no input: "bare" ends after the name of the
test, "says none" adds that the test takes no input, "says add" names the input to add, "add or
drop" also names the key to drop, and "drop + note" also says that the test's `*args` or `**kwargs`
takes no key of a case, where the test has one.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1566/forms/says-add"
CASES = (BASE / "cases.py").read_text()


def swap(text: str, pairs: list[tuple[str, str]]) -> str:
    for old, new in pairs:
        assert text.count(old) == 1, f"moved: {old[:40]!r}"
        text = text.replace(old, new)
    return text


OBJECT = (
    "- A type checker reads the call against the test's parameters, and the runner checks each "
    "input's type when it can read the annotation. To pass a wrong type on purpose, declare the "
    "input `object`.\n"
)
RULES = swap(
    (BASE / "FORM.md").read_text(),
    [(OBJECT, OBJECT + "- `*args` and `**kwargs` take no key of a case.\n")],
)
RUN = swap(
    (BASE / "run.py").read_text(),
    [
        (
            "        for name, p in inspect.signature(case.test).parameters.items()\n    }\n",
            "        for name, p in inspect.signature(case.test).parameters.items()\n"
            "        if p.kind not in (p.VAR_POSITIONAL, p.VAR_KEYWORD)\n    }\n",
        )
    ],
)
ADD = '                    else f"add the input {key} to {shape.name}"\n'
LINE = '                faults.append(f"{who} gives {key}, which is no input of {shape.name}: {way}")\n'
DROP = 'f"add the input {key} to {shape.name}, or drop {key} from {label}"'
STAR = '''def star_of(test: Any) -> str:
    """The `**kwargs` of the test as it is written, else its `*args`, else nothing."""
    stars = {p.kind: p.name for p in inspect.signature(test).parameters.values()}
    if inspect.Parameter.VAR_KEYWORD in stars:
        return f"**{stars[inspect.Parameter.VAR_KEYWORD]}"
    if inspect.Parameter.VAR_POSITIONAL in stars:
        return f"*{stars[inspect.Parameter.VAR_POSITIONAL]}"
    return ""


def refuse_case(
'''

versions = {
    "bare": swap(
        RUN,
        [(LINE, '                end = f": {way}" if params else ""\n' + LINE.replace(": {way}", "{end}"))],
    ),
    "says-none": swap(RUN, [(ADD, '                    else f"{shape.name} takes no input"\n')]),
    "says-add": RUN,
    "add-or-drop": swap(RUN, [(ADD, f"                    else {DROP}\n")]),
    "drop-note": swap(
        RUN,
        [
            ("def refuse_case(\n", STAR),
            (
                ADD,
                f"                    else {DROP}\n"
                '                    + (f"; {star_of(shape.fn)} takes no key of a case" if star_of(shape.fn) else "")\n',
            ),
        ],
    ),
}
for name, run in versions.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
