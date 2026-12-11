"""Derive a port in which each case names each input, from a port in which defaults stay.

usage: to_none.py <test file> <output file>

For each test that has a `name = case(test, …)` at the top of the file, drop each `= use(…)`
default, and give `input=use(…)` in each case that leaves the input out. Then format only the
statements this changed, so that the diff holds nothing else. A test with no case keeps its
defaults. Throwaway, never merged.
"""

from __future__ import annotations

import ast
import os
import subprocess
import sys
from pathlib import Path

RUFF = os.environ.get("RUFF", "ruff")


def is_call_of(node: ast.AST | None, name: str) -> bool:
    return isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id == name


def cases_of(tree: ast.Module) -> dict[str, list[ast.Assign]]:
    found: dict[str, list[ast.Assign]] = {}
    for node in tree.body:
        if isinstance(node, ast.Assign) and is_call_of(node.value, "case"):
            call = node.value
            assert isinstance(call, ast.Call)
            if call.args and isinstance(call.args[0], ast.Name):
                found.setdefault(call.args[0].id, []).append(node)
    return found


def main() -> None:
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    data = src.read_bytes()  # ast gives columns in UTF-8 bytes
    text = data.decode()
    tree = ast.parse(text)
    starts = [0]
    for line in data.splitlines(keepends=True):
        starts.append(starts[-1] + len(line))

    def at(line: int, col: int) -> int:
        return starts[line - 1] + col

    cases = cases_of(tree)
    edits: list[tuple[int, int, bytes]] = []
    for fn in tree.body:
        if not isinstance(fn, ast.FunctionDef) or fn.name not in cases:
            continue
        a = fn.args
        pos = a.posonlyargs + a.args
        pairs = list(zip(pos[len(pos) - len(a.defaults) :], a.defaults))
        pairs += [(x, d) for x, d in zip(a.kwonlyargs, a.kw_defaults) if d is not None]
        moved: list[tuple[str, str]] = []
        for arg, default in pairs:
            if not is_call_of(default, "use"):
                continue
            left = arg.annotation or arg  # cut from the end of the annotation to the end of the default
            assert left.end_lineno and left.end_col_offset is not None and default.end_lineno
            edits.append(
                (
                    at(left.end_lineno, left.end_col_offset),
                    at(default.end_lineno, default.end_col_offset or 0),
                    b"",
                )
            )
            moved.append((arg.arg, ast.get_source_segment(text, default) or ""))
        for assign in cases[fn.name]:
            call = assign.value
            assert isinstance(call, ast.Call)
            have = {k.arg for k in call.keywords}
            add = "".join(f", {n}={given}" for n, given in moved if n not in have)
            if add:
                last = max([*call.args, *call.keywords], key=lambda n: (n.end_lineno, n.end_col_offset))
                assert last.end_lineno and last.end_col_offset is not None
                spot = at(last.end_lineno, last.end_col_offset)
                edits.append((spot, spot, add.encode()))

    for start, end, new in sorted(edits, reverse=True):
        data = data[:start] + new + data[end:]
    out.write_bytes(data)

    # format the changed statements alone, from the bottom up, so that no range moves
    new_tree = ast.parse(data.decode())  # a SyntaxError here means a stripped default broke the order
    spans: list[tuple[int, int]] = []
    new_cases = cases_of(new_tree)
    for fn in new_tree.body:
        if isinstance(fn, ast.FunctionDef) and fn.name in new_cases:
            spans.append((fn.lineno, fn.body[0].lineno - 1))
            spans += [(c.lineno, c.end_lineno or c.lineno) for c in new_cases[fn.name]]
    for first, last in sorted(spans, reverse=True):
        subprocess.run(
            [RUFF, "format", "--isolated", "--line-length", "100", "--quiet"]
            # as if written fresh: a comma left from a longer form must not keep it exploded
            + ["--config", "format.skip-magic-trailing-comma = true"]
            + ["--range", f"{first}:1-{last + 1}:1", str(out)],  # `N-N` is an empty range
            check=True,
        )


if __name__ == "__main__":
    main()
