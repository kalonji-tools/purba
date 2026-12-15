"""Write the rules, the runner and the `cases.py` of each form of the rating into ../forms/<form>/.

The base is the rules and the `cases.py` of the rating of a fixture's refusals and raises:
../../rating-1548/forms/sketch/, with the runner at ../../run.py. The forms differ only in the
words of the lines of a stock: a stock that a case left changed, and each refusal of a broken
stock. "where" adds where each sits, and puts the two fingerprints of a changed stock on two lines
under it. "way out" adds what to change, and says that an async generator method also yields.
"both" makes the two changes.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
BASE = TOP / "rating-1548/forms/sketch"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (TOP / "run.py").read_text()

WHERE = [
    ("    who = name\n", '    who = f"{name} at {def_at(stock)}"\n'),
    (
        'return f"{name}.{method} is async',
        'return f"{name}.{method} at {def_at(function)} is async',
    ),
    ("{name}.{method} yields", "{name}.{method} yields at {first_yield(function)}"),
    (
        'after restore at {at}: "\n        f"{after!r} != {before!r}",',
        "after restore at {at}\"\n        f\"\\n{' ' * 21}expected  {before!r}"
        "\\n{' ' * 21}reading   {after!r}\",",
    ),
]
SIGNATURES = '''STOCK_SIGNATURES = {
    "sample": "(self)",
    "discard": "(self, value, /)",
    "open": "(self)",
    "checkpoint": "(self, value, /)",
    "restore": "(self, value, mark, /)",
    "fingerprint": "(self, value, /)",
}


def stock_fault('''
WAY_OUT = [
    ("def stock_fault(", SIGNATURES),
    (
        'subclasses Samples and Checkpoints"',
        'subclasses Samples and Checkpoints: drop one of them"',
    ),
    (
        'neither Samples nor Checkpoints"',
        'neither Samples nor Checkpoints: add Samples or Checkpoints"',
    ),
    (
        '{base} and no Fingerprints"',
        '{base} and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)"',
    ),
    (
        'lacks {method} of {base}"',
        'lacks {method} of {base}: add def {method}{STOCK_SIGNATURES[method]}"',
    ),
    (
        '            return f"{name}.{method} is async"\n',
        '            both = " and yields" if inspect.isasyncgenfunction(function) else ""\n'
        '            returns = " that returns the value" if both and method in ("sample", "open")'
        ' else ""\n'
        '            return f"{name}.{method} is async{both}: make {method} a plain def{returns}"\n',
    ),
    (
        '            return f"{name}.{method} yields"\n',
        '            undo = {"sample": "discard", "open": "restore"}.get(method)\n'
        '            fix = f"return the value, and undo it in {undo}" if undo else f"make {method} '
        'a plain def"\n'
        '            return f"{name}.{method} yields: {fix}"\n',
    ),
]


def swap(run: str, pairs: list[tuple[str, str]]) -> str:
    for old, new in pairs:
        assert run.count(old) == 1, f"moved: {old[:40]!r}"
        run = run.replace(old, new)
    return run


forms = {
    "sketch": RUN,
    "where": swap(RUN, WHERE),
    "way-out": swap(RUN, WAY_OUT),
    "both": swap(swap(RUN, WAY_OUT), WHERE),
}
for name, run in forms.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
