"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "drop + note" of the rating of the line of a key given to a test that
takes no input: ../../rating-1569/forms/drop-note/. In each version, the runner refuses a later case
whose inputs have the syntax tree of an earlier case of its test, under `same-inputs`, and the rules
name that check. The versions differ only in the end of the line of a case that unpacks its inputs,
of a test that takes no input: "bare" asks to name each input, "add or drop" says to add each input
to the test or to drop what the case unpacks, and "drop + note" also says that the test's `*args`
or `**kwargs` takes no key of a case, where the test has one.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1569/forms/drop-note"
CASES = (BASE / "cases.py").read_text()


def swap(text: str, pairs: list[tuple[str, str]]) -> str:
    for old, new in pairs:
        assert text.count(old) == 1, f"moved: {old[:40]!r}"
        text = text.replace(old, new)
    return text


ROW = (
    "  | `parameter-by-position` | a case or a `use(…)` gives a value by position: "
    '`case(test_lend, use(cat), use(stocked))`, `use(stocked, ("Dune",))` | yes |\n'
)
RULES = swap(
    (BASE / "FORM.md").read_text(),
    [
        ("- **Seven checks put a name", "- **Eight checks put a name"),
        (
            ROW,
            ROW
            + "  | `same-inputs` | a case gives each input an expression of the same syntax tree as "
            "an earlier case of its test | yes |\n",
        ),
    ],
)
NAMES = (
    'BY_POSITION = "parameter-by-position"  # a value by position in `use(…)` or `case(…)`\n'
    'PRACTICE = {"stock-parameter-set", "temporary-directory-left", "file-left-in-tree", BY_POSITION}\n'
)
CALL = "    call = case_call(case, src)\n"
RUN = swap(
    (BASE / "run.py").read_text(),
    [
        (
            NAMES,
            NAMES.replace("BY_POSITION}", "BY_POSITION, SAME_INPUTS}").replace(
                "PRACTICE", 'SAME_INPUTS = "same-inputs"  # a case gives the inputs of an earlier case\n'
                "SEEN: dict[tuple[int, frozenset[tuple[str | None, str]]], tuple[str, int]] = {}\n"
                "PRACTICE",
            ),
        ),
        (
            CALL,
            CALL
            + "    if call is not None:  # the inputs as syntax trees: order and spacing do not count\n"
            "        given = frozenset(\n"
            "            [(kw.arg, ast.dump(kw.value)) for kw in call.keywords]\n"
            "            + [(p, ast.dump(a)) for p, a in zip(params, call.args[1:])]\n"
            "        )\n"
            "        earlier, line = SEEN.setdefault((id(shape), given), (label, case.line))\n"
            "        if earlier != label:\n"
            "            faults.append(\n"
            '                f"[{SAME_INPUTS}] {label} gives the inputs of {earlier} (line {line}): "\n'
            '                "give it inputs of its own, or remove it"\n'
            "            )\n",
        ),
    ],
)
UNPACK = (
    "        faults.append(\n"
    '            f"{who} unpacks its inputs with {star}: name each input, as case({shape.name}, {each})"\n'
    "        )\n"
)
DROP = (
    "        unpacked = sorted(\n"
    "            [a for a in call.args[1:] if isinstance(a, ast.Starred)]\n"
    "            + [kw for kw in call.keywords if kw.arg is None],\n"
    "            key=lambda n: (n.lineno, n.col_offset),\n"
    "        )\n"
    "        text = src.path.read_text()\n"
    '        dropped = " and ".join(" ".join(ast.get_source_segment(text, n).split()) for n in unpacked)\n'
    "        faults.append(\n"
    '            f"{who} unpacks its inputs with {star}: name each input, as case({shape.name}, {each})"\n'
    "            if params\n"
    '            else f"{who} unpacks its inputs with {star}: add each input to {shape.name}, "\n'
    '            f"or drop {dropped} from {label}"\n'
    "{note}"
    "        )\n"
)
NOTE = '            + (f"; {star_of(shape.fn)} takes no key of a case" if star_of(shape.fn) else "")\n'

versions = {
    "bare": RUN,
    "add-or-drop": swap(RUN, [(UNPACK, DROP.replace("{note}", ""))]),
    "drop-note": swap(RUN, [(UNPACK, DROP.replace("{note}", NOTE))]),
}
for name, run in versions.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
