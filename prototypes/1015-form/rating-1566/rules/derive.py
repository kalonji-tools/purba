"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "both" of the rating of the lines of a case: ../../rating-1554/forms/both/.
In each version, `*args` and `**kwargs` take no input that a case gives, a test may have them,
and the rules no longer promise a hint for a misspelled or missing input. The versions differ only in the end of the line
of a key that a case gives to a test that takes no input: "bare" ends after the name of the test,
"says none" adds that the test takes no input, and "says add" names the change.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1554/forms/both"
CASES = (BASE / "cases.py").read_text()


def swap(text: str, pairs: list[tuple[str, str]]) -> str:
    for old, new in pairs:
        assert text.count(old) == 1, f"moved: {old[:40]!r}"
        text = text.replace(old, new)
    return text


RULES = swap((BASE / "FORM.md").read_text(), [("a misspelled or missing input (with a hint)", "a misspelled or missing input")])
RUN = swap(
    (BASE / "run.py").read_text(),
    [
        (
            "        return dict(inspect.signature(self.fn).parameters)\n",
            "        return {\n"
            "            n: p\n"
            "            for n, p in inspect.signature(self.fn).parameters.items()\n"
            "            if p.kind not in (p.VAR_POSITIONAL, p.VAR_KEYWORD)\n"
            "        }\n",
        ),
        (
            "    if node.args.vararg or node.args.kwarg:\n"
            '        shape.faults.append(f"line {node.lineno}: `*args` or `**kwargs`: name each input")\n',
            "",
        ),
    ],
)
WAY = "                way = f\"did you mean {near[0]}?\" if near else f\"{shape.name} takes {', '.join(params)}\"\n"
LINE = '                faults.append(f"{who} gives {key}, which is no input of {shape.name}: {way}")\n'


def ending(none: str) -> list[tuple[str, str]]:
    """The way out of a key that no input is near: each input, or `none` where the test has none."""
    return [
        (
            WAY,
            "                way = (\n"
            '                    f"did you mean {near[0]}?"\n'
            "                    if near\n"
            "                    else f\"{shape.name} takes {', '.join(params)}\"\n"
            "                    if params\n"
            f"                    else {none}\n"
            "                )\n",
        )
    ]


versions = {
    "bare": swap(
        RUN,
        [
            (
                LINE,
                '                end = f": {way}" if params else ""\n'
                + LINE.replace(": {way}", "{end}"),
            )
        ],
    ),
    "says-none": swap(RUN, ending('f"{shape.name} takes no input"')),
    "says-add": swap(RUN, ending('f"add the input {key} to {shape.name}"')),
}
for name, run in versions.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
