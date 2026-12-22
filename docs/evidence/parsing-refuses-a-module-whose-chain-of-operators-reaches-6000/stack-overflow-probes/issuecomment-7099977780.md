## Probes for the records, 2: CPython's words for each module

The post pass of `aa5bb1e8` found that three claims link no probe that shows CPython's half: the 17 modules, the t-string, and a second `*`. This probe writes each module, compiles it on four CPython builds with `compile(source, path, "exec")`, and runs purba on it. The wheel is built with `mise run build` from `de5cd02b`. `aa5bb1e8` changes only records after it.

```
module                                 3.12.14, 3.13.13              3.14.4, 3.14.10t              purba, exit 4
─────────────────────────────────────  ────────────────────────────  ────────────────────────────  ─────────────────────────────
the 17 modules that the count puts at 6,000:
m00 y = -×6000 x                       MemoryError                   MemoryError                   MemoryError
m01 -×6000 x = 1, in a def             MemoryError                   MemoryError                   MemoryError
m02 not ×3000, then -×3000             MemoryError                   MemoryError                   MemoryError
m03 +-~ ×2000                          MemoryError                   MemoryError                   MemoryError
m04 a, then -×6000 (a binary -)        MemoryError                   MemoryError                   MemoryError
m05 6 rows of -×1000, joined by 5 (    MemoryError                   MemoryError                   MemoryError
m06 -( ×200, then -×5800               MemoryError                   MemoryError                   MemoryError
m07 6 rows of -×1000, joined by 5 [    MemoryError                   MemoryError                   MemoryError
m08 6 rows of -×1000, joined by 5 {    MemoryError                   MemoryError                   MemoryError
m09 -×6000 split by line breaks in ()  MemoryError                   MemoryError                   MemoryError
m10 -×6000 split by comments in ()     MemoryError                   MemoryError                   MemoryError
m11 -×6000 split by backslashes        MemoryError                   MemoryError                   MemoryError
m12 -×6000 in an f-string field        MemoryError                   MemoryError                   MemoryError
m13 (-×6000 x)[0]                      MemoryError                   MemoryError                   MemoryError
m14 lambda: -×6000 x                   MemoryError                   MemoryError                   MemoryError
m15 [*, then -×5999 x]                 MemoryError                   MemoryError                   MemoryError
m16 a *, then -×5999                   MemoryError                   MemoryError                   MemoryError
other rows:
m17 a +, then -×5999                   MemoryError                   MemoryError                   MemoryError
m18 x = t"{, then -×6000               invalid syntax 1:6            MemoryError                   MemoryError
m19 * * x = 1                          invalid syntax 1:3            invalid syntax 1:3            Starred expression cannot be
                                                                                                    used here
m20 y = [* * x]                        Invalid star expression 1:8   Invalid star expression 1:8   the same
m21 f(* * x)                           Invalid star expression 1:5   Invalid star expression 1:5   the same
```

`MemoryError` is `MemoryError: Parser stack overflowed - Python source too complex to parse`, on CPython and in purba's line. Each pair of builds in a column gives the same words for each row.

<details><summary>The full output</summary>

```
m00.py  y = -x6000
m01.py  -x6000 = 1, in a def
m02.py  not x3000 then -x3000
m03.py  +-~ x2000
m04.py  a, then -x6000
m05.py  6 rows of -x1000, joined by 5 (
m06.py  -( x200, then -x5800
m07.py  6 rows of -x1000, joined by 5 [
m08.py  6 rows of -x1000, joined by 5 {
m09.py  -x6000 split by line breaks in ()
m10.py  -x6000 split by comments in ()
m11.py  -x6000 split by backslashes
m12.py  -x6000 in an f-string field
m13.py  (-x6000 x)[0]
m14.py  lambda: -x6000
m15.py  [* then -x5999]
m16.py  a * then -x5999
m17.py  a + then -x5999
m18.py  t"{ then -x6000
m19.py  * * x = 1
m20.py  y = [* * x]
m21.py  f(* * x)
3.12.14
  m00.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m01.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m02.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m07.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m09.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m10.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m11.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m12.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m13.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m14.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m15.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m16.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m17.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m18.py  SyntaxError: invalid syntax 1:6
  m19.py  SyntaxError: invalid syntax 1:3
  m20.py  SyntaxError: Invalid star expression 1:8
  m21.py  SyntaxError: Invalid star expression 1:5
3.13.13
  m00.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m01.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m02.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m07.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m09.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m10.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m11.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m12.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m13.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m14.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m15.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m16.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m17.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m18.py  SyntaxError: invalid syntax 1:6
  m19.py  SyntaxError: invalid syntax 1:3
  m20.py  SyntaxError: Invalid star expression 1:8
  m21.py  SyntaxError: Invalid star expression 1:5
3.14.4
  m00.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m01.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m02.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m07.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m09.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m10.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m11.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m12.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m13.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m14.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m15.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m16.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m17.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m18.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m19.py  SyntaxError: invalid syntax 1:3
  m20.py  SyntaxError: Invalid star expression 1:8
  m21.py  SyntaxError: Invalid star expression 1:5
3.14.10t
  m00.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m01.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m02.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m07.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m09.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m10.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m11.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m12.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m13.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m14.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m15.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m16.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m17.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m18.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  m19.py  SyntaxError: invalid syntax 1:3
  m20.py  SyntaxError: Invalid star expression 1:8
  m21.py  SyntaxError: Invalid star expression 1:5
purba, wheel from de5cd02b
  m00.py  exit 4  m00.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m01.py  exit 4  m01.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m02.py  exit 4  m02.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m03.py  exit 4  m03.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m04.py  exit 4  m04.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m05.py  exit 4  m05.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m06.py  exit 4  m06.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m07.py  exit 4  m07.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m08.py  exit 4  m08.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m09.py  exit 4  m09.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m10.py  exit 4  m10.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m11.py  exit 4  m11.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m12.py  exit 4  m12.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m13.py  exit 4  m13.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m14.py  exit 4  m14.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m15.py  exit 4  m15.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m16.py  exit 4  m16.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m17.py  exit 4  m17.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m18.py  exit 4  m18.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
  m19.py  exit 4  m19.py project error: SyntaxError: Starred expression cannot be used here
  m20.py  exit 4  m20.py project error: SyntaxError: Starred expression cannot be used here
  m21.py  exit 4  m21.py project error: SyntaxError: Starred expression cannot be used here
```

</details>

<details><summary>The scripts</summary>

```python
"""The modules that the count of PR 1199 puts at 6,000, and other rows; CPython's words.

Usage: python -I probe2-1199.py <dir> [--write]
With --write, writes each module into <dir> as m<NN>.py. Without it, compiles each
module in <dir> and prints CPython's result for each.
"""

import pathlib
import sys

N = 6000


def nest(runs, open_="(", close=")"):
    """runs[i] operators, then an open bracket, ..., the last run, then x."""
    s = ""
    for r in runs[:-1]:
        s += "-" * r + open_
    return s + "-" * runs[-1] + "x" + close * (len(runs) - 1)


ROWS = [
    # the 17 modules that the count puts at 6,000
    ("y = -x6000", "y = " + "-" * N + "x\n"),
    ("-x6000 = 1, in a def", "def test_deep():\n    " + "-" * N + "x = 1\n"),
    ("not x3000 then -x3000", "y = " + "not " * 3000 + "-" * 3000 + "x\n"),
    ("+-~ x2000", "y = " + "+-~" * 2000 + "x\n"),
    ("a, then -x6000", "y = a " + "-" * N + "b\n"),
    ("6 rows of -x1000, joined by 5 (", "y = " + nest([1000] * 6) + "\n"),
    ("-( x200, then -x5800", "y = " + nest([1] * 200 + [5800]) + "\n"),
    ("6 rows of -x1000, joined by 5 [", "y = " + nest([1000] * 6, "[", "]") + "\n"),
    ("6 rows of -x1000, joined by 5 {", "y = " + nest([1000] * 6, "{", "}") + "\n"),
    ("-x6000 split by line breaks in ()", "y = (" + "-\n" * N + "x)\n"),
    ("-x6000 split by comments in ()", "y = (" + "- # c\n" * N + "x)\n"),
    ("-x6000 split by backslashes", "y = " + "-\\\n" * N + "x\n"),
    ("-x6000 in an f-string field", 'y = f"{' + "-" * N + 'x}"\n'),
    ("(-x6000 x)[0]", "y = (" + "-" * N + "x)[0]\n"),
    ("lambda: -x6000", "y = lambda: " + "-" * N + "x\n"),
    ("[* then -x5999]", "y = [*" + "-" * 5999 + "x]\n"),
    ("a * then -x5999", "y = a *" + "-" * 5999 + "b\n"),
    # other rows
    ("a + then -x5999", "y = a +" + "-" * 5999 + "b\n"),
    ('t"{ then -x6000', 'x = t"{' + "-" * N + 'x}"\n'),
    ("* * x = 1", "* * x = 1\n"),
    ("y = [* * x]", "y = [* * x]\n"),
    ("f(* * x)", "f(* * x)\n"),
]

out = pathlib.Path(sys.argv[1])
if "--write" in sys.argv:
    out.mkdir(exist_ok=True)
    for i, (label, src) in enumerate(ROWS):
        (out / f"m{i:02}.py").write_text(src)
        print(f"m{i:02}.py  {label}")
    sys.exit(0)

print(sys.version.split()[0] + sys.abiflags)
for i, (label, _) in enumerate(ROWS):
    path = out / f"m{i:02}.py"
    try:
        compile(path.read_text(), str(path), "exec")
        r = "compiles"
    except (MemoryError, SyntaxError) as e:
        r = f"{type(e).__name__}: {getattr(e, 'msg', e)}"
        if isinstance(e, SyntaxError):
            r += f" {e.lineno}:{e.offset}"
    print(f"  m{i:02}.py  {r}")
```

```bash
#!/usr/bin/env bash
# Writes the modules of probe2-1199.py, compiles each on four CPython builds,
# and runs purba on each with the wheel built from the head given as $1.
set -u
S=<a scratch folder>
U=$HOME/.local/share/uv/python
D=$S/m2-1199
rm -rf "${D:?}"
P312=$U/cpython-3.12.14-linux-x86_64-gnu/bin/python3.12
"$P312" -I "$S/probe2-1199.py" "$D" --write
for b in "$P312" "$U/cpython-3.13.13-linux-x86_64-gnu/bin/python3.13" \
  "$U/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14" \
  "$U/cpython-3.14.10+freethreaded-linux-x86_64-gnu/bin/python3.14t"; do
  "$b" -I "$S/probe2-1199.py" "$D"
done
echo "purba, wheel from $1"
for f in "$D"/m*.py; do
  "$S/probe1199/.venv-probe/bin/purba" "$f" >"$S/p2.out" 2>&1
  code=$?
  echo "  $(basename "$f")  exit $code  $(head -1 "$S/p2.out" | sed "s#$D/##")"
done
rm -f "$S/p2.out"
```

</details>

Assisted-by: Claude:claude-opus-5-5
