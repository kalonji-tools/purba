## Probes for the records, 4: purba before the change, on the deep rows

The new record cites these exits on `781867ec`. A wheel built with `mise run build` from `781867ec`, Linux, CPython 3.12.14. Each module is `def test_deep():`, the line its name gives, and `    assert 1 == 1`. `w1192.py` below writes them; `run1192.sh` runs `purba` on each and prints the exit and the first line.

```
$ for f in test_t_*.py test_v_*.py; do purba "$f"; echo "exit $?"; done   # wheel from 781867ec
test_t_lines_200000.py             exit 139  <nothing>
test_t_minus_100000.py             exit 139  <nothing>
test_t_minus_200000.py             exit 139  <nothing>
test_t_minus_50000.py              exit 4    test_t_minus_50000.py project error: SyntaxError: Invalid assignment target 0 cases; 1 project error 
test_t_minus_5999.py               exit 4    test_t_minus_5999.py project error: SyntaxError: Invalid assignment target 0 cases; 1 project error 
test_t_minus_6000.py               exit 4    test_t_minus_6000.py project error: SyntaxError: Invalid assignment target 0 cases; 1 project error 
test_t_nest_200x29.py              exit 4    test_t_nest_200x29.py project error: SyntaxError: Invalid assignment target 0 cases; 1 project error 
test_t_nest_200x5999.py            exit 139  <nothing>
test_t_not_200000.py               exit 139  <nothing>
test_t_star_200000.py              exit 139  <nothing>
test_t_star_20000.py               exit 4    test_t_star_20000.py project error: SyntaxError: Starred expression cannot be used here 0 cases; 1 proje
test_t_star_50000.py               exit 139  <nothing>
test_t_star_5000.py                exit 4    test_t_star_5000.py project error: SyntaxError: Starred expression cannot be used here 0 cases; 1 projec
test_t_starminus_100000.py         exit 139  <nothing>
test_v_sub_200000.py               exit 139  <nothing>
test_v_sub_5999.py                 exit 4    test_v_sub_5999.py project error: MemoryError: Parser stack overflowed - Python source too complex to pa
```

<details><summary>The scripts</summary>

```python
"""Write one module per row into the directory given, for purba to run.

Each module is `def test_deep():`, then the line, then `    assert 1 == 1`.
"""

import pathlib
import sys

out = pathlib.Path(sys.argv[1])
out.mkdir(exist_ok=True)


def nest(runs, tail):
    s = ""
    for r in runs[:-1]:
        s += "-" * r + "("
    return s + "-" * runs[-1] + tail + ")" * (len(runs) - 1)


ROWS = {
    "t_minus_5999": "-" * 5999 + "x = 1",
    "t_minus_6000": "-" * 6000 + "x = 1",
    "t_minus_50000": "-" * 50000 + "x = 1",
    "t_minus_100000": "-" * 100000 + "x = 1",
    "t_minus_200000": "-" * 200000 + "x = 1",
    "t_not_200000": "not " * 200000 + "x = 1",
    "v_sub_5999": "y = (" + "-" * 5999 + "x)[0]",
    "v_sub_200000": "y = (" + "-" * 200000 + "x)[0]",
    "t_nest_200x5999": nest([5999] * 200, "x") + " = 1",
    "t_nest_200x29": nest([29] * 200, "x") + " = 1",
    "t_lines_200000": "(" + "-\n" * 200000 + "x) = 1",
    "t_star_200000": "* " * 200000 + "x = 1",
    "t_starminus_100000": "*-" * 100000 + "x = 1",
}
for name, line in ROWS.items():
    (out / f"test_{name}.py").write_text(
        "def test_deep():\n    " + line + "\n    assert 1 == 1\n"
    )
```

The rows `test_t_star_5000.py`, `test_t_star_20000.py` and `test_t_star_50000.py` were written by:

```bash
for n in 5000 20000 50000; do printf 'def test_deep():\n    %sx = 1\n    assert 1 == 1\n' "$(printf '* %.0s' $(seq $n))" > m1192/test_t_star_$n.py; done
```

```bash
#!/usr/bin/env bash
# usage: run1192.sh <purba binary> <dir of modules>
# Runs purba on each module; prints exit code and the first line of output.
set -u
for f in "$2"/test_*.py; do
  out=$("$1" "$f" 2>&1)
  code=$?
  first=$(printf '%s\n' "$out" | grep -v '^\s*$' | head -2 | tr '\n' ' ' | cut -c1-110)
  printf '%-34s exit %-4s %s\n' "$(basename "$f")" "$code" "${first:-<nothing>}"
done
```

</details>

Assisted-by: Claude:claude-opus-5-5
