"""What a port costs in each form: lines, `case(…)` statements, defaults that no case reaches, and
the lines that one new input changes when every case of a test shares it.

usage: count.py <port in which defaults stay> <the same port derived by to_none.py>

A new input is `clock: Clock = use(clock)`, added to one test with cases at a time; to_none.py then
derives the form in which each case names it. Throwaway, never merged.
"""

from __future__ import annotations

import ast
import difflib
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).parent
RUFF = os.environ.get("RUFF", "ruff")


def cases_of(tree: ast.Module) -> dict[str, list[ast.Assign]]:
    found: dict[str, list[ast.Assign]] = {}
    for node in tree.body:
        call = node.value if isinstance(node, ast.Assign) else None
        if isinstance(call, ast.Call) and getattr(call.func, "id", None) == "case" and call.args:
            if isinstance(call.args[0], ast.Name):
                found.setdefault(call.args[0].id, []).append(node)  # type: ignore[arg-type]
    return found


def uses(fn: ast.FunctionDef) -> list[str]:
    a = fn.args
    pos = a.posonlyargs + a.args
    pairs = list(zip(pos[len(pos) - len(a.defaults) :], a.defaults))
    pairs += [(x, d) for x, d in zip(a.kwonlyargs, a.kw_defaults) if d is not None]
    return [x.arg for x, d in pairs if isinstance(d, ast.Call) and getattr(d.func, "id", "") == "use"]


def changed(old: str, new: str) -> str:
    plus = minus = 0
    for line in difflib.unified_diff(old.splitlines(), new.splitlines(), lineterm="", n=0):
        if line.startswith("+") and not line.startswith("+++"):
            plus += 1
        elif line.startswith("-") and not line.startswith("---"):
            minus += 1
    return f"+{plus} -{minus}"


def add_input(text: str, test: str) -> str:
    """`text` with `clock: Clock = use(clock)` after the last parameter of `test`, formatted."""
    data = text.encode()
    fn = next(n for n in ast.parse(text).body if isinstance(n, ast.FunctionDef) and n.name == test)
    a = fn.args
    last_arg = (a.posonlyargs + a.args)[-1]
    last = a.defaults[-1] if a.defaults else (last_arg.annotation or last_arg)
    assert last.end_lineno and last.end_col_offset is not None
    spot = sum(len(x) for x in data.splitlines(keepends=True)[: last.end_lineno - 1])
    spot += last.end_col_offset
    data = data[:spot] + b", clock: Clock = use(clock)" + data[spot:]
    with tempfile.NamedTemporaryFile("wb", suffix=".py", delete=False) as f:
        f.write(data)
    first, end = fn.lineno, fn.body[0].lineno
    subprocess.run(
        [RUFF, "format", "--isolated", "--line-length", "100", "--quiet"]
        + ["--config", "format.skip-magic-trailing-comma = true"]
        + ["--range", f"{first}:1-{end}:1", f.name],
        check=True,
    )
    out = Path(f.name).read_text()
    os.unlink(f.name)
    return out


def to_none(text: str) -> str:
    with tempfile.TemporaryDirectory() as d:
        src, out = Path(d, "stay.py"), Path(d, "none.py")
        src.write_text(text)
        subprocess.run([sys.executable, "-I", str(HERE / "to_none.py"), src, out], check=True)
        return out.read_text()


def report(label: str, text: str) -> None:
    tree = ast.parse(text)
    cases = cases_of(tree)
    stmts = [c for cs in cases.values() for c in cs]
    flat = {
        c.targets[0].id: " ".join((ast.get_source_segment(text, c) or "").split())  # type: ignore[attr-defined]
        for c in stmts
    }
    longest = max(flat, key=lambda k: len(flat[k]))
    tall = max(stmts, key=lambda c: (c.end_lineno or c.lineno) - c.lineno)
    dead = [
        f"{fn.name}.{p}"
        for fn in tree.body
        if isinstance(fn, ast.FunctionDef) and fn.name in cases
        for p in uses(fn)
        if all(p in {k.arg for k in c.value.keywords} for c in cases[fn.name])  # type: ignore[attr-defined]
    ]
    print(f"  {label}")
    print(f"    lines of the file           {len(text.splitlines())}")
    print(f"    case(…) statements          {len(stmts)}, on {sum((c.end_lineno or c.lineno) - c.lineno + 1 for c in stmts)} lines")
    print(f"    longest, on one line        {len(flat[longest])} characters ({longest})")
    print(f"    tallest                     {(tall.end_lineno or tall.lineno) - tall.lineno + 1} lines ({tall.targets[0].id})")  # type: ignore[attr-defined]
    print(f"    defaults that no case uses  {len(dead)}{': ' + ', '.join(dead) if dead else ''}")


def main() -> None:
    stay_path, none_path = Path(sys.argv[1]), Path(sys.argv[2])
    stay, none = stay_path.read_text(), none_path.read_text()
    assert to_none(stay) == none, f"{none_path} is not to_none.py of {stay_path}"
    print(stay_path.name)
    report("defaults stay", stay)
    report("each case names each input", none)
    print("  one new input that every case of the test shares, lines changed:")
    for test, cs in cases_of(ast.parse(stay)).items():
        grown = add_input(stay, test)
        print(
            f"    {test:<28} {len(cs)} case(s)   defaults stay {changed(stay, grown):<8}"
            f"   each case names it {changed(none, to_none(grown))}"
        )


if __name__ == "__main__":
    main()
