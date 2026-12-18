"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "pieces" of the rating of `raises` and `warns`, which main took:
../../rating-1616/forms/pieces/.

Both versions read the expected value of a comparison by main's rule: a literal, or an input that
each case gives a literal, alone or inside a list, a tuple, a set or a dict. A test with no case
compares to no input: the input keeps its default, which no case gives.

"main" takes any expression as the type of `isinstance` and as the argument of `startswith` and
`endswith`, as purba's `main` does. A failed `isinstance` shows the text of its type.

"named-expected" takes the argument of `startswith` and `endswith` as an expected value, as a
comparison does. The type of `isinstance` is a class by its name: a name or a dotted name that the
test does not bind, an input that each case gives a name or a dotted name, or a tuple or a `|` of
them. A refused type takes the line of a computed expected value, and ends with "and isinstance
takes a class by its name". A failed `isinstance` whose type holds an input shows the class that
the case gave.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1616/forms/pieces"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:60]!r}"
    return text.replace(old, new)


# ── the rules ────────────────────────────

KIND_RULE = (
    "  - `assert isinstance(reading, T)` holds when the reading is an instance of `T`: a class's "
    "name, a dotted name, or a tuple of them. A failure shows the reading's type.\n"
)
KIND_RULE_MAIN = (
    "  - `assert isinstance(reading, T)` holds when the reading is an instance of `T`, and `T` is "
    "any expression. A failure shows the reading's type, and `T` as written: "
    "`expected  an instance of kind`.\n"
)
KIND_RULE_NAMED = (
    "  - `assert isinstance(reading, T)` holds when the reading is an instance of `T`. `T` is a "
    "class by its name: a name or a dotted name that the test does not bind, or a tuple or a `|` "
    "of them (`int | None`). `T` may also be an input that each case gives a name or a dotted "
    "name. A failure shows the reading's type, and the class: `expected  an instance of Order`.\n"
    "    A computed `T` is refused: `assert isinstance(order, type(other))` is refused; write "
    "`assert isinstance(order, Order)`, or take the class as an input.\n"
)
AFFIX_RULE = (
    "  - `assert reading.startswith(x)` and `assert reading.endswith(x)` take an expected value "
    "`x`, as a comparison does. A failure shows the reading, and `expected  to start with 'x'`.\n"
)
AFFIX_RULE_MAIN = (
    "  - `assert reading.startswith(x)` and `assert reading.endswith(x)` take any expression as "
    "`x`; it is no expected value. A failure shows the reading, and `expected  to start with 'x'`.\n"
)
NO_CASE_RULE = "- An input that a check uses as its expected value takes a literal in every case.\n"
NO_CASE_RULE_NEW = (
    "- An input that a check uses as its expected value takes a literal in every case. A test with "
    "no case compares to no input: the input keeps its default, which no case gives.\n"
)
NO_CASE_RULE_NAMED = NO_CASE_RULE_NEW + (
    "- An input that `isinstance` takes as `T` takes a class's name or a dotted name in every "
    "case. A test with no case takes no input as `T`.\n"
)

# ── the runner ────────────────────────────

NO_CASE = '''        for name in sorted(inputs_named(expected, shape)):
            if shape.params[name].default is not inspect.Parameter.empty:
                shape.faults.append(
                    f"{where}: the expected value compares to the input `{name}`, which no case "
                    "gives; write a literal, or give it in each case"
                )
'''
CHECK = '''    if form == "isinstance":
        assert expected is not None
        kind_text = ast.unparse(expected)
        if (why := class_or_why(expected, shape.fn.__globals__)) is not None:
            shape.faults.append(
                f"{where}: `isinstance(reading, T)` takes a class as T: {why}; write the class's "
                "name, a dotted name, or a tuple of them"
            )
    elif expected is not None:
        if (why := expected_or_why(expected, shape, src)) is not None:
            shape.faults.append(
                f"{where}: the expected value {why}; write a literal, or take it as an input of "
                "the case"
            )
        shape.expected_inputs |= inputs_named(expected, shape)
'''
CHECK_MAIN = '''    if form == "isinstance":
        assert expected is not None
        kind_text = ast.unparse(expected)  # any expression, as main has it
    elif form == "compare":  # the argument of `startswith` and `endswith` is any expression
        assert expected is not None
        if (why := expected_or_why(expected, shape, src)) is not None:
            shape.faults.append(
                f"{where}: the expected value {why}; write a literal, or take it as an input of "
                "the case"
            )
        shape.expected_inputs |= inputs_named(expected, shape)
''' + NO_CASE
CHECK_NAMED = '''    if form == "isinstance":
        assert expected is not None
        given = inputs_named(expected, shape)
        kind_text = "" if given else ast.unparse(expected)  # "": show the class the case gave
        if (part := computed_part(expected, shape)) is not None:
            shape.faults.append(
                f"{where}: the expected value computes `{part}`, and isinstance takes a class by "
                "its name"
            )
        shape.type_inputs |= given
        for name in sorted(given):
            if shape.params[name].default is not inspect.Parameter.empty:
                shape.faults.append(
                    f"{where}: isinstance takes the input `{name}` as its class, which no case "
                    "gives; write the class's name, or give it in each case"
                )
    elif expected is not None:
        if (why := expected_or_why(expected, shape, src)) is not None:
            shape.faults.append(
                f"{where}: the expected value {why}; write a literal, or take it as an input of "
                "the case"
            )
        shape.expected_inputs |= inputs_named(expected, shape)
''' + NO_CASE

FIELD = "    made_in_raises: set[str] = field(default_factory=set)\n"
FIELD_NAMED = (
    "    type_inputs: set[str] = field(default_factory=set)  # inputs a case fills with a class\n"
    + FIELD
)
ALLOWED = "\n\nALLOWED_CHECKS = ("
COMPUTED_PART = '''

def computed_part(node: ast.expr, shape: Shape, union: bool = False) -> str | None:
    """The part of the `T` of `isinstance(reading, T)` that is no class by its name, or None. A
    class by its name is a name or a dotted name that the test does not bind, an input alone, or a
    tuple or a `|` of them; `None` may sit in a `|`."""
    if isinstance(node, ast.Tuple) and node.elts:
        return next((p for p in (computed_part(e, shape) for e in node.elts) if p), None)
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.BitOr):
        return computed_part(node.left, shape, True) or computed_part(node.right, shape, True)
    if union and isinstance(node, ast.Constant) and node.value is None:
        return None
    chain = dotted(node)
    if (
        chain is None
        or chain[0] in stored(shape.node.body)
        or (len(chain) > 1 and chain[0] in shape.params)
    ):
        return ast.unparse(node)
    return None'''
CASE_VALUE = '''            faults.append(f"gives {kw.arg}=…, an expected value, which {why}")
'''
CASE_VALUE_NAMED = CASE_VALUE + '''        if kw.arg in shape.type_inputs and dotted(kw.value) is None:
            faults.append(
                f"gives {kw.arg}=…, the class of an isinstance, which computes "
                f"`{ast.unparse(kw.value)}`, and isinstance takes a class by its name"
            )
'''
SHOWN = '''    if check.form == "isinstance":
        return f"an instance of {check.kind_text}"
'''
SHOWN_NAMED = '''    if check.form == "isinstance":  # a type that holds an input: the class its case gave
        return f"an instance of {check.kind_text or class_text(expected)}"
'''
EXPECTED_TEXT = "\n\ndef expected_text("
CLASS_TEXT = '''

def class_text(value: object) -> str:
    """A class by its name, or a tuple of them, as a failed `isinstance` shows it."""
    if isinstance(value, tuple):
        return f"({', '.join(map(class_text, value))})"
    return getattr(value, "__qualname__", None) or str(value)'''

VERSIONS = {
    "main": (
        once(RUN, CHECK, CHECK_MAIN),
        once(
            once(once(RULES, KIND_RULE, KIND_RULE_MAIN), AFFIX_RULE, AFFIX_RULE_MAIN),
            NO_CASE_RULE,
            NO_CASE_RULE_NEW,
        ),
    ),
    "named-expected": (
        once(
            once(
                once(
                    once(
                        once(once(RUN, CHECK, CHECK_NAMED), FIELD, FIELD_NAMED),
                        ALLOWED,
                        COMPUTED_PART + ALLOWED,
                    ),
                    CASE_VALUE,
                    CASE_VALUE_NAMED,
                ),
                SHOWN,
                SHOWN_NAMED,
            ),
            EXPECTED_TEXT,
            CLASS_TEXT + EXPECTED_TEXT,
        ),
        once(once(RULES, KIND_RULE, KIND_RULE_NAMED), NO_CASE_RULE, NO_CASE_RULE_NAMED),
    ),
}

for name, (run, rules) in VERSIONS.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(rules)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
