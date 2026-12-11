"""Seed a failure: drop the input <name> from the first `case(<test>, …)` of <file>, in place.

usage: seed.py <file> <test> <name>
Prints the case's line before and after, or says the case already leaves the input out.
"""

import ast
import pathlib
import sys

path, test, name = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
text = path.read_text()
lines = text.splitlines(keepends=True)
call = next(
    n.value
    for n in ast.parse(text).body
    if isinstance(n, ast.Assign)
    and isinstance(n.value, ast.Call)
    and isinstance(n.value.func, ast.Name)
    and n.value.func.id == "case"
    and isinstance(n.value.args[0], ast.Name)
    and n.value.args[0].id == test
)
print("before:", ast.get_source_segment(text, call))
kw = next((k for k in call.keywords if k.arg == name), None)
if kw is None:
    print(f"the case already leaves out {name}")
    sys.exit(0)
items = [*call.args, *call.keywords]
prev = items[items.index(kw) - 1]  # cut from the end of the item before it, so the comma goes too


def at(line: int | None, col: int | None) -> int:
    assert line is not None and col is not None
    return sum(len(x.encode()) for x in lines[: line - 1]) + col


data = text.encode()
data = data[: at(prev.end_lineno, prev.end_col_offset)] + data[at(kw.end_lineno, kw.end_col_offset) :]
path.write_bytes(data)
new = next(n.value for n in ast.parse(data.decode()).body if isinstance(n, ast.Assign) and n.lineno == call.lineno)
print("after: ", ast.get_source_segment(data.decode(), new))
