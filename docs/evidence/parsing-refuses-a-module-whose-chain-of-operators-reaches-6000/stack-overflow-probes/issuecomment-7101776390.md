## Probes for the records, 5: the rows of post pass 3

The wheels are built with `mise run build`: one from `de5cd02b`, since `47304a8e` changes only comments in `crates/` after it, and one from `781867ec`, `main` before the change. CPython is `compile(source, path, "exec")`. The four builds give the same result for each row.

**A. The levels of a binary operator, a `*`, and a statement.** The smallest `n` that CPython 3.12.14, 3.13.13, 3.14.4 and 3.14.10t refuse with the `MemoryError`:

```
row                     smallest refused n
──────────────────────  ──────────────────
y = -×n x               5,968
y = a - -×n x           5,968
y = a * -×n x           5,968
y = [-×n x]             5,957
y = [*-×n x]            5,963
-×n x, a statement      5,970
```

A binary operator before a row adds no level, and a `*` after `[` makes the row 6 levels shallower. CPython gives `test_chain_after_brackets.py` of `parse.rs` its error at the bracket: `too many nested parentheses 1:205`.

**B. A value just short of 6,000, in a def, wheel from `de5cd02b`:** `y = -×5990 x` and `y = -×5999 x` each give the `MemoryError` line and `1 case: 1 blocked`.

**C. The modules that exit 139 on `781867ec`** ([probe 4](https://github.com/kalonji-tools/purba/pull/1199#issuecomment-7101046225)), **wheel from `de5cd02b`:** each exits 4 with the `MemoryError` line and `0 cases`.

**D. Rows that `set_expr_ctx` does not follow, 200,000 deep, in a def, wheel from `781867ec`:** `y = lambda:×…`, `y = x if y else ×…` and `y = a ** -×…` each exit 4 with the `MemoryError` line and `1 case: 1 blocked`. None crashes.

<details><summary>The full output</summary>

```
== A. CPython
3.12.14
  y = -×n x              smallest refused n = 5968
  y = a - -×n x          smallest refused n = 5968
  y = a * -×n x          smallest refused n = 5968
  y = [-×n x]            smallest refused n = 5957
  y = [*-×n x]           smallest refused n = 5963
  -×n x, a statement     smallest refused n = 5970
  test_chain_after_brackets.py  too many nested parentheses 1:205
3.13.13
  y = -×n x              smallest refused n = 5968
  y = a - -×n x          smallest refused n = 5968
  y = a * -×n x          smallest refused n = 5968
  y = [-×n x]            smallest refused n = 5957
  y = [*-×n x]           smallest refused n = 5963
  -×n x, a statement     smallest refused n = 5970
  test_chain_after_brackets.py  too many nested parentheses 1:205
3.14.4
  y = -×n x              smallest refused n = 5968
  y = a - -×n x          smallest refused n = 5968
  y = a * -×n x          smallest refused n = 5968
  y = [-×n x]            smallest refused n = 5957
  y = [*-×n x]           smallest refused n = 5963
  -×n x, a statement     smallest refused n = 5970
  test_chain_after_brackets.py  too many nested parentheses 1:205
3.14.10t
  y = -×n x              smallest refused n = 5968
  y = a - -×n x          smallest refused n = 5968
  y = a * -×n x          smallest refused n = 5968
  y = [-×n x]            smallest refused n = 5957
  y = [*-×n x]           smallest refused n = 5963
  -×n x, a statement     smallest refused n = 5970
  test_chain_after_brackets.py  too many nested parentheses 1:205

== B. a value just short of 6,000, wheel from de5cd02b
  test_value_5990.py  exit 4  test_value_5990.py project error: MemoryError: Parser stack overflowed - Python source too  | 1 case: 1 blocked; 1 project error
  test_value_5999.py  exit 4  test_value_5999.py project error: MemoryError: Parser stack overflowed - Python source too  | 1 case: 1 blocked; 1 project error

== C. the modules that exit 139 on 781867ec, wheel from de5cd02b
  test_t_lines_200000.py  exit 4  test_t_lines_200000.py project error: MemoryError: Parser stack overflowed - Python source  | 0 cases; 1 project error
  test_t_minus_100000.py  exit 4  test_t_minus_100000.py project error: MemoryError: Parser stack overflowed - Python source  | 0 cases; 1 project error
  test_t_minus_200000.py  exit 4  test_t_minus_200000.py project error: MemoryError: Parser stack overflowed - Python source  | 0 cases; 1 project error
  test_t_nest_200x5999.py  exit 4  test_t_nest_200x5999.py project error: MemoryError: Parser stack overflowed - Python sourc  | 0 cases; 1 project error
  test_t_not_200000.py  exit 4  test_t_not_200000.py project error: MemoryError: Parser stack overflowed - Python source t  | 0 cases; 1 project error
  test_t_star_50000.py  exit 4  test_t_star_50000.py project error: MemoryError: Parser stack overflowed - Python source t  | 0 cases; 1 project error
  test_t_star_200000.py  exit 4  test_t_star_200000.py project error: MemoryError: Parser stack overflowed - Python source   | 0 cases; 1 project error
  test_t_starminus_100000.py  exit 4  test_t_starminus_100000.py project error: MemoryError: Parser stack overflowed - Python so  | 0 cases; 1 project error
  test_v_sub_200000.py  exit 4  test_v_sub_200000.py project error: MemoryError: Parser stack overflowed - Python source t  | 0 cases; 1 project error

== D. rows that set_expr_ctx does not follow, wheel from 781867ec
  test_lambda.py  exit 4  test_lambda.py project error: MemoryError: Parser stack overflowed - Python source too com  | 1 case: 1 blocked; 1 project error
  test_ifelse.py  exit 4  test_ifelse.py project error: MemoryError: Parser stack overflowed - Python source too com  | 1 case: 1 blocked; 1 project error
  test_power.py  exit 4  test_power.py project error: MemoryError: Parser stack overflowed - Python source too comp  | 1 case: 1 blocked; 1 project error
```

</details>

<details><summary>The scripts</summary>

```python
"""The smallest n at which CPython refuses each row; and CPython on one module.

Usage: python -I k5-1199.py
"""

import sys

ROWS = {
    "y = -×n x": lambda n: "y = " + "-" * n + "x\n",
    "y = a - -×n x": lambda n: "y = a - " + "-" * n + "x\n",
    "y = a * -×n x": lambda n: "y = a * " + "-" * n + "x\n",
    "y = [-×n x]": lambda n: "y = [" + "-" * n + "x]\n",
    "y = [*-×n x]": lambda n: "y = [*" + "-" * n + "x]\n",
    "-×n x, a statement": lambda n: "-" * n + "x\n",
}


def refused(src):
    try:
        compile(src, "m.py", "exec")
    except MemoryError:
        return True
    return False


def smallest(make):
    lo, hi = 1, 7000
    while lo < hi:
        mid = (lo + hi) // 2
        if refused(make(mid)):
            hi = mid
        else:
            lo = mid + 1
    return lo


print(sys.version.split()[0] + sys.abiflags)
for label, make in ROWS.items():
    print(f"  {label:22} smallest refused n = {smallest(make)}")

after = "y = " + "(" * 201 + "1" + ")" * 201 + "\nz = " + "-" * 6000 + "x\n"
try:
    compile(after, "test_chain_after_brackets.py", "exec")
    print("  test_chain_after_brackets.py  compiles")
except SyntaxError as e:
    print(f"  test_chain_after_brackets.py  {e.msg} {e.lineno}:{e.offset}")
```

```bash
#!/usr/bin/env bash
# Probe 5 of PR 1199. Parts:
#   A. k5-1199.py on four CPython builds: the levels of a binary operator, a *,
#      and a statement; and CPython's place for test_chain_after_brackets.py;
#   B. the wheel from de5cd02b (47304a8e changes no code after it) on a value of
#      5,990 and 5,999 - in a def;
#   C. the wheel from de5cd02b on each module that exits 139 on 781867ec;
#   D. the wheel from 781867ec on rows of lambda:, if-else and a ** -, 200,000
#      deep.
set -u
S=<a scratch folder>
U=$HOME/.local/share/uv/python
P312=$U/cpython-3.12.14-linux-x86_64-gnu/bin/python3.12
HEAD=$S/probe1199/.venv-probe
MAIN=$S/vmain1192

run_purba() { # wheel venv, module
  "$1/bin/purba" "$2" >"$S/p5.out" 2>&1
  local code=$?
  echo "  $(basename "$2")  exit $code  $(grep -v '^$' "$S/p5.out" | head -1 | sed 's#.*/##' | cut -c1-90)  | $(grep -v '^$' "$S/p5.out" | tail -1)"
}

echo "== A. CPython"
for b in "$P312" "$U/cpython-3.13.13-linux-x86_64-gnu/bin/python3.13" \
  "$U/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14" \
  "$U/cpython-3.14.10+freethreaded-linux-x86_64-gnu/bin/python3.14t"; do
  "$b" -I "$S/k5-1199.py"
done

echo
echo "== B. a value just short of 6,000, wheel from de5cd02b"
D=$S/m5-1199
rm -rf "${D:?}"
mkdir -p "$D"
for n in 5990 5999; do
  printf 'def test_deep():\n    y = %sx\n    assert 1 == 1\n' "$(printf -- '-%.0s' $(seq $n))" >"$D/test_value_$n.py"
  run_purba "$HEAD" "$D/test_value_$n.py"
done

echo
echo "== C. the modules that exit 139 on 781867ec, wheel from de5cd02b"
for f in test_t_lines_200000 test_t_minus_100000 test_t_minus_200000 test_t_nest_200x5999 \
  test_t_not_200000 test_t_star_50000 test_t_star_200000 test_t_starminus_100000 test_v_sub_200000; do
  run_purba "$HEAD" "$S/m1192/$f.py"
done

echo
echo "== D. rows that set_expr_ctx does not follow, wheel from 781867ec"
for f in test_lambda test_ifelse test_power; do
  run_purba "$MAIN" "$S/m1192b/$f.py"
done
rm -f "$S/p5.out"
```

The modules of C come from `w1192.py` and the loop of probe 4. The modules of D come from this script:

```python
"""Other chains, 200,000 deep, outside set_expr_ctx: do they crash purba?"""

import pathlib
import sys

out = pathlib.Path(sys.argv[1])
out.mkdir(exist_ok=True)
N = 200000
ROWS = {
    "await": "async def test_deep():\n    y = " + "await " * N + "x\n",
    "lambda": "def test_deep():\n    y = " + "lambda: " * N + "x\n",
    "ifelse": "def test_deep():\n    y = " + "x if y else " * N + "x\n",
    "power": "def test_deep():\n    y = " + "a ** -" * N + "x\n",
    "minus_value": "def test_deep():\n    y = " + "-" * N + "x\n",
    "star_value": "def test_deep():\n    y = [" + "* " * N + "x]\n",
}
for name, src in ROWS.items():
    (out / f"test_{name}.py").write_text(src + "    assert 1 == 1\n")
```

</details>

Assisted-by: Claude:claude-opus-5-5
