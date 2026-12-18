"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "main" that the person picked in the rating of the undo line with the
suggestion: ../../rating-1575/forms/main/.

Both versions refuse a test with no case that compares to an input: the input keeps its default,
so no case gives it a literal.

"containers" keeps the base: an input may sit at any depth of a list, a tuple, a set or a dict on
the expected side, and each case gives each such input a literal.

"main" takes an input on the expected side only alone, as purba's `main` does; a list, a tuple, a
set or a dict that holds one computes its expected value.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1575/forms/main"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:60]!r}"
    return text.replace(old, new)


# ── both versions ────────────────────────────

NO_CASE_RULE = "- An input that a check uses as its expected value takes a literal in every case.\n"
NO_CASE_RULE_NEW = (
    "- An input that a check uses as its expected value takes a literal in every case. A test with "
    "no case compares to no input: the input keeps its default, which no case gives.\n"
)
NO_CASE = "        shape.expected_inputs |= inputs_named(expected, shape)\n"
NO_CASE_NEW = '''        shape.expected_inputs |= inputs_named(expected, shape)
        for name in sorted(inputs_named(expected, shape)):
            if shape.params[name].default is not inspect.Parameter.empty:
                shape.faults.append(
                    f"{where}: the expected value compares to the input `{name}`, which no case "
                    "gives; write a literal, or give it in each case"
                )
'''

# ── "main" ────────────────────────────

SIDE_RULE = (
    "- **One side is the expected value:** a literal, operators on literals (`\"7\" * 20 + \"\\n\"`), "
    "an input of the test, or a list, tuple, set or dict of these.\n"
)
SIDE_RULE_MAIN = (
    "- **One side is the expected value:** a literal, operators on literals (`\"7\" * 20 + \"\\n\"`), "
    "a list, tuple, set or dict of these, or an input of the test alone.\n"
    "  An input inside a list, tuple, set or dict computes the expected value: "
    "`assert members == [name]` is refused.\n"
)
EXPECTED = '''def expected_or_why(node: ast.expr, shape: Shape, src: Source) -> str | None:
    """An expected value is a literal, an input of the test, or a list, tuple, set or dict
    of these."""
    if isinstance(node, ast.Name) and node.id in shape.params:
        return None
    if isinstance(node, (ast.List, ast.Tuple, ast.Set)):
        return next((w for w in (expected_or_why(e, shape, src) for e in node.elts) if w), None)
    if isinstance(node, ast.Dict):
        return next(
            (
                w
                for w in (
                    expected_or_why(e, shape, src)
                    for e in [*node.keys, *node.values]
                    if e is not None
                )
                if w
            ),
            None,
        )
    return literal_or_why(node, src)
'''
EXPECTED_MAIN = '''def expected_or_why(node: ast.expr, shape: Shape, src: Source) -> str | None:
    """An expected value is a literal, an input of the test alone, or a list, tuple, set or dict
    of literals."""
    if isinstance(node, ast.Name) and node.id in shape.params:
        return None
    if isinstance(node, (ast.List, ast.Tuple, ast.Set, ast.Dict)) and inputs_named(node, shape):
        return (
            f"computes `{ast.unparse(node)}`; an expected value is a literal, or operators on "
            "literals, so the test cannot compute what the code computes"
        )
    return literal_or_why(node, src)
'''

common_run = once(RUN, NO_CASE, NO_CASE_NEW)
common_rules = once(RULES, NO_CASE_RULE, NO_CASE_RULE_NEW)

for name, (run, rules) in {
    "containers": (common_run, common_rules),
    "main": (once(common_run, EXPECTED, EXPECTED_MAIN), once(common_rules, SIDE_RULE, SIDE_RULE_MAIN)),
}.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(rules)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
