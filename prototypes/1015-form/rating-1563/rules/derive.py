"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<form>/.

The base is the version "both" that the person picked in the rating of the lines of a stock:
../../rating-1551/forms/both/. `main` prints its words. The versions differ only in the lines of a
broken stock, and in one sentence of the rules sheet. "main" names the first fault of a stock, as
`main` does. "each" names each fault, on a line of its own. "exact" changes three ways out: no
`def fingerprint` that the class has, the method that a misspelled one stands for, and the base to
drop. "both" makes the two changes. In each version, the rules sheet no longer says that a stock
subclasses both bases, or that only a `Checkpoints` stock needs `Fingerprints`.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1551/forms/both"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()

START = "def stock_fault(stock: type) -> str | None:\n"
END = "\n\n\ndef tunes_in("

STOCK_FAULT = '''def stock_fault(stock: type) -> list[str]:
    """The lines that refuse a broken stock, in this order: both or neither of Samples and
    Checkpoints, no Fingerprints, each method that it lacks, then each method that is async or
    yields. A method that only its base declares counts as lacked. `each` gives each fault, or
    else the first; `exact` names the base to drop and the method that a misspelled one stands
    for, and asks for no `def fingerprint` that the class has."""
    each, exact = EACH, EXACT
    name = stock.__qualname__
    who = f"{name} at {def_at(stock)}"
    samples, checkpoints = issubclass(stock, Samples), issubclass(stock, Checkpoints)

    def has(method: str) -> bool:
        found = getattr(stock, method, None)
        return found is not None and not getattr(found, "__isabstractmethod__", False)

    if samples and checkpoints:
        drop = "one of them"
        mine = [b for b, _, ms in STOCK_METHODS[:2] if any(has(m) for m in ms)]
        if exact and len(mine) == 1:
            other = "Checkpoints" if mine == ["Samples"] else "Samples"
            drop = f"{other}, as {name} has no method of it"
        return [f"{who} subclasses Samples and Checkpoints: drop {drop}"]
    if not samples and not checkpoints:
        if not issubclass(stock, Fingerprints):
            return []
        return [f"{who} subclasses Fingerprints, and neither Samples nor Checkpoints: add Samples or Checkpoints"]
    faults = []
    if not issubclass(stock, Fingerprints):
        base = "Samples" if samples else "Checkpoints"
        add = "" if exact and has("fingerprint") else " and def fingerprint(self, value, /)"
        faults.append(f"[stock-without-fingerprints] {who} subclasses {base} and no Fingerprints: add Fingerprints{add}")
    methods = [(b, m) for b, kind, ms in STOCK_METHODS if issubclass(stock, kind) for m in ms]
    named = {m for _, _, ms in STOCK_METHODS for m in ms}
    own = [n for n, v in vars(stock).items() if inspect.isfunction(v) and n not in named]
    for base, method in methods:
        if not has(method):
            near = difflib.get_close_matches(method, own, n=1) if exact else []
            fix = (
                f"rename {near[0]} at {def_at(vars(stock)[near[0]])} to {method}"
                if near
                else f"add def {method}{STOCK_SIGNATURES[method]}"
            )
            faults.append(f"{who} lacks {method} of {base}: {fix}")
    for _, method in methods:
        if not has(method):
            continue
        function = getattr(stock, method)
        if inspect.iscoroutinefunction(function) or inspect.isasyncgenfunction(function):
            both = " and yields" if inspect.isasyncgenfunction(function) else ""
            returns = " that returns the value" if both and method in ("sample", "open") else ""
            faults.append(f"{name}.{method} at {def_at(function)} is async{both}: make {method} a plain def{returns}")
        elif inspect.isgeneratorfunction(function):
            undo = {"sample": "discard", "open": "restore"}.get(method)
            fix = f"return the value, and undo it in {undo}" if undo else f"make {method} a plain def"
            faults.append(f"{name}.{method} yields at {first_yield(function)}: {fix}")
    return faults if each else faults[:1]'''

CALL = [
    (
        "        fault = stock_fault(factory)\n        return tune_faults + ([fault] if fault else [])\n",
        "        return tune_faults + stock_fault(factory)\n",
    ),
]

SHEET = [
    ("`discard(value)` after it), `Checkpoints[T, M]`", "`discard(value)` after it) or `Checkpoints[T, M]`"),
    ("`restore(value, mark)`), or both.", "`restore(value, mark)`)."),
    (
        "For each check, the fixture also subclasses `Fingerprints[T]` (`fingerprint(value)`) or "
        "`Checkpoints`. A stock that offers neither is refused before the run.",
        "The fixture also subclasses `Fingerprints[T]` (`fingerprint(value)`), or the stock is refused "
        "before the run.",
    ),
    (
        "**A `Checkpoints` stock also subclasses `Fingerprints`,** or it is refused before the run. "
        "The runner takes its fingerprint",
        "**The runner takes the fingerprint of a `Checkpoints` stock**",
    ),
    (
        "the fixture of a `Checkpoints` stock subclasses no `Fingerprints`",
        "the fixture of a stock subclasses no `Fingerprints`",
    ),
    (
        "and a `Checkpoints` stock with no `Fingerprints`. A refusal",
        "and a stock with no `Fingerprints`. A refusal",
    ),
]
FIRST = [
    (
        "A refusal names every fault at once.",
        "A refusal names every fault at once, but a refusal of a stock names only its first fault.",
    ),
]


def swap(text: str, pairs: list[tuple[str, str]]) -> str:
    for old, new in pairs:
        assert text.count(old) == 1, f"moved: {old[:40]!r}"
        text = text.replace(old, new)
    return text


def runner(each: bool, exact: bool) -> str:
    start, end = RUN.index(START), RUN.index(END)
    function = STOCK_FAULT.replace("EACH, EXACT", f"{each}, {exact}")
    return swap(RUN[:start] + function + RUN[end:], CALL)


rules = swap(RULES, SHEET)
forms = {
    "main": (runner(False, False), swap(rules, FIRST)),
    "each": (runner(True, False), rules),
    "exact": (runner(False, True), swap(rules, FIRST)),
    "both": (runner(True, True), rules),
}
for name, (run, sheet) in forms.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(sheet)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
