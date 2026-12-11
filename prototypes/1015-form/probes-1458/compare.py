"""Scratch probe for #1458: for each later case of a test, is it the same as an earlier one by TEXT
(what selection sees: the AST of the call's keywords, in any order) and by VALUE (what execution
sees: `==` on each input, a `use(…)` by its factory and its arguments)? Not committed."""

from __future__ import annotations

import ast
import importlib
import sys
from pathlib import Path
from typing import Any

from cases import Case, Use


def text_of(src: str) -> dict[str, tuple[str, str]]:
    """name → (test name, keywords' AST) for each `name = case(test, …)` statement."""
    found: dict[str, tuple[str, str]] = {}
    for node in ast.parse(src).body:
        if not (isinstance(node, ast.Assign) and isinstance(node.value, ast.Call)):
            continue
        call = node.value
        if not (isinstance(call.func, ast.Name) and call.func.id == "case"):
            continue
        test = ast.unparse(call.args[0])
        kws = sorted((k.arg or "**", ast.dump(k.value)) for k in call.keywords)
        found[node.targets[0].id] = (test, repr(kws))  # type: ignore[attr-defined]
    return found


def same_value(a: Any, b: Any) -> bool:
    if isinstance(a, Use) and isinstance(b, Use):
        return (
            a.factory is b.factory
            and same_value(a.args, b.args)
            and same_value(a.kwargs, b.kwargs)
        )
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same_value(a[k], b[k]) for k in a)
    if isinstance(a, tuple) and isinstance(b, tuple):
        return len(a) == len(b) and all(same_value(x, y) for x, y in zip(a, b))
    return bool(a == b)


for path in sys.argv[1:]:
    src = Path(path).read_text()
    texts = text_of(src)
    sys.path.insert(0, str(Path(path).resolve().parent))
    module = importlib.import_module(Path(path).stem)
    cases = {k: v for k, v in vars(module).items() if isinstance(v, Case)}
    seen: list[str] = []
    for name in texts:
        for earlier in seen:
            if texts[earlier][0] != texts[name][0]:
                continue
            by_text = texts[earlier][1] == texts[name][1]
            try:
                by_value: object = same_value(cases[earlier].inputs, cases[name].inputs)
            except Exception as error:  # noqa: BLE001 - the probe reports what == raised
                by_value = f"raises {type(error).__name__}"
            text = "same" if by_text else "other"
            print(f"{name:11} vs {earlier:11} text={text:5} value={by_value}")
        seen.append(name)
