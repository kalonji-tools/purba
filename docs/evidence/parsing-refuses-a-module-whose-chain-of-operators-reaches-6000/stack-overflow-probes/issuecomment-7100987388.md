## Probes for the records, 3: the rows of post pass 2

Each claim that post pass 2 found unlinked, or found false, links a part of this probe. The wheel is built with `mise run build` from `de5cd02b`. `222d914b` changes only comments in `crates/` after it. The scripts and the full output are folded below.

**A. The rows that post pass 2 named.**

```
module                                    3.12.14              3.13.13, 3.14.4, 3.14.10t    purba, exit 4
────────────────────────────────────────  ───────────────────  ───────────────────────────  ──────────────────────────────────
p00 y = -×3000, then not×3000             invalid syntax       invalid syntax               MemoryError, 0 cases
p01 y = [~×3000, then *×3000]             invalid syntax       invalid syntax               MemoryError, 0 cases
p02 y = a -, then not×5999                invalid syntax 1:9   MemoryError                  MemoryError, 0 cases
p03 (-×5990 x)[0] = 1, in a def           MemoryError          MemoryError                  MemoryError, 1 case: 1 blocked
p04 (-×5990 x).a = 1, in a def            MemoryError          MemoryError                  MemoryError, 1 case: 1 blocked
p05 -×5999 x = 1, in a def                MemoryError          MemoryError                  Invalid assignment target, 0 cases
p06 lambda:×200000, then 201 (            MemoryError          MemoryError                  too many nested parentheses
p07 y = [* *, then -×5998]                Invalid star         Invalid star expression      MemoryError, 0 cases
                                          expression
p08 y = {**, then -×5999}                 MemoryError          MemoryError                  exit 2: 0 cases, no line
```

`MemoryError` is `MemoryError: Parser stack overflowed - Python source too complex to parse`. p08 has no test, so purba does not load it; the count does not refuse it.

**B. The smallest row of each operator that CPython refuses**, by a search over the length with `k1192.py`: 5,964 at the top level as a target on 3.12.14 and 5,963 on the other three; 5,968 as a value; 5,957 in a def on 3.12.14 and 5,955 on the other three; 5,958 before a subscript. Each operator gives the same length.

**C. purba before the change**, a wheel from `781867ec`, on the 18 modules of probe 2 (m00-m17): each gives `0 cases` and exit 2, so it parses, except m01, a target in a def, which gives `Invalid assignment target`.

**D. A fourth arm of its own.** `crates/command/src/lib.rs` of `d620f05f`, with an arm for `Error::Overflow` beside the arms of `Decode` and `Syntax`, on `222d914b`:

```
$ git diff 222d914b -- crates/command/src/lib.rs
-        Ok(Err(error)) => {
+        Ok(Err(purba_parsing::Error::Decode(error))) => {
+            let error = purba_execution::Error::project(error.to_string());
+            return stopped(report, &path, &error);
+        }
+        Ok(Err(purba_parsing::Error::Overflow(error))) => {
+            let error = purba_execution::Error::project(error.to_string());
+            return stopped(report, &path, &error);
+        }
+        Ok(Err(purba_parsing::Error::Syntax(error))) => {
$ cargo clippy -p purba-command
error: this function has too many lines (104/100)
error: could not compile `purba-command` (lib) due to 1 previous error
```

The part D of the script below adds the arm beside the one merged arm, which makes three arms, and clippy passes on it. The commands above replace it.

**E. `**` counted in the chain.** With `| TokenKind::DoubleStar` added to the arm of the operators, `cargo test -q -p purba-parsing --test parse` gives 38 passed, and `-p purba-command --test run` gives 16 passed. The bats cases did not run on it.

<details><summary>The full output of A, B, C and E</summary>

```
== A. the rows named by post pass 2
p00.py  y = -x3000, then not x3000
p01.py  y = [~x3000, then * x3000]
p02.py  y = a -, then not x5999
p03.py  (-x5990 x)[0] = 1, in a def
p04.py  (-x5990 x).a = 1, in a def
p05.py  -x5999 x = 1, in a def
p06.py  lambda: x200000, then 201 (
p07.py  y = [* *, then -x5998]
p08.py  y = {**, then -x5999}
3.12.14
  p00.py  SyntaxError: invalid syntax 1:1000
  p01.py  SyntaxError: invalid syntax 1:1000
  p02.py  SyntaxError: invalid syntax 1:9
  p03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p07.py  SyntaxError: Invalid star expression 1:8
  p08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
3.13.13
  p00.py  SyntaxError: invalid syntax 1:1000
  p01.py  SyntaxError: invalid syntax 1:1000
  p02.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p07.py  SyntaxError: Invalid star expression 1:8
  p08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
3.14.4
  p00.py  SyntaxError: invalid syntax 1:1000
  p01.py  SyntaxError: invalid syntax 1:1000
  p02.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p07.py  SyntaxError: Invalid star expression 1:8
  p08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
3.14.10t
  p00.py  SyntaxError: invalid syntax 1:1000
  p01.py  SyntaxError: invalid syntax 1:1000
  p02.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p03.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p04.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p05.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p06.py  MemoryError: Parser stack overflowed - Python source too complex to parse
  p07.py  SyntaxError: Invalid star expression 1:8
  p08.py  MemoryError: Parser stack overflowed - Python source too complex to parse
purba, wheel from de5cd02b
  p00.py  exit 4  p00.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse  | 0 cases; 1 project error
  p01.py  exit 4  p01.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse  | 0 cases; 1 project error
  p02.py  exit 4  p02.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse  | 0 cases; 1 project error
  p03.py  exit 4  p03.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse  | 1 case: 1 blocked; 1 project error
  p04.py  exit 4  p04.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse  | 1 case: 1 blocked; 1 project error
  p05.py  exit 4  p05.py project error: SyntaxError: Invalid assignment target  | 0 cases; 1 project error
  p06.py  exit 4  p06.py project error: SyntaxError: too many nested parentheses  | 0 cases; 1 project error
  p07.py  exit 4  p07.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse  | 0 cases; 1 project error
  p08.py  exit 2  0 cases  | 0 cases

== B. the smallest row of each operator that CPython refuses
3.12.14 
  top  OPx = 1         op='-'     smallest refused=5964 (MemoryError)
  top  OPx = 1         op='+'     smallest refused=5964 (MemoryError)
  top  OPx = 1         op='~'     smallest refused=5964 (MemoryError)
  top  OPx = 1         op='not '  smallest refused=5964 (MemoryError)
  top  OPx = 1         op='- '    smallest refused=5964 (MemoryError)
  top  y = OPx         op='-'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='+'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='~'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='not '  smallest refused=5968 (MemoryError)
  top  y = OPx         op='- '    smallest refused=5968 (MemoryError)
  def  OPx = 1         op='-'     smallest refused=5957 (MemoryError)
  def  OPx = 1         op='+'     smallest refused=5957 (MemoryError)
  def  OPx = 1         op='~'     smallest refused=5957 (MemoryError)
  def  OPx = 1         op='not '  smallest refused=5957 (MemoryError)
  def  OPx = 1         op='- '    smallest refused=5957 (MemoryError)
  top  y = (OPx)[0]    op='-'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='+'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='~'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='not '  smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='- '    smallest refused=5958 (MemoryError)
3.13.13 
  top  OPx = 1         op='-'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='+'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='~'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='not '  smallest refused=5963 (MemoryError)
  top  OPx = 1         op='- '    smallest refused=5963 (MemoryError)
  top  y = OPx         op='-'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='+'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='~'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='not '  smallest refused=5968 (MemoryError)
  top  y = OPx         op='- '    smallest refused=5968 (MemoryError)
  def  OPx = 1         op='-'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='+'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='~'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='not '  smallest refused=5955 (MemoryError)
  def  OPx = 1         op='- '    smallest refused=5955 (MemoryError)
  top  y = (OPx)[0]    op='-'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='+'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='~'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='not '  smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='- '    smallest refused=5958 (MemoryError)
3.14.4 
  top  OPx = 1         op='-'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='+'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='~'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='not '  smallest refused=5963 (MemoryError)
  top  OPx = 1         op='- '    smallest refused=5963 (MemoryError)
  top  y = OPx         op='-'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='+'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='~'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='not '  smallest refused=5968 (MemoryError)
  top  y = OPx         op='- '    smallest refused=5968 (MemoryError)
  def  OPx = 1         op='-'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='+'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='~'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='not '  smallest refused=5955 (MemoryError)
  def  OPx = 1         op='- '    smallest refused=5955 (MemoryError)
  top  y = (OPx)[0]    op='-'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='+'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='~'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='not '  smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='- '    smallest refused=5958 (MemoryError)
3.14.10 t
  top  OPx = 1         op='-'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='+'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='~'     smallest refused=5963 (MemoryError)
  top  OPx = 1         op='not '  smallest refused=5963 (MemoryError)
  top  OPx = 1         op='- '    smallest refused=5963 (MemoryError)
  top  y = OPx         op='-'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='+'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='~'     smallest refused=5968 (MemoryError)
  top  y = OPx         op='not '  smallest refused=5968 (MemoryError)
  top  y = OPx         op='- '    smallest refused=5968 (MemoryError)
  def  OPx = 1         op='-'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='+'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='~'     smallest refused=5955 (MemoryError)
  def  OPx = 1         op='not '  smallest refused=5955 (MemoryError)
  def  OPx = 1         op='- '    smallest refused=5955 (MemoryError)
  top  y = (OPx)[0]    op='-'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='+'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='~'     smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='not '  smallest refused=5958 (MemoryError)
  top  y = (OPx)[0]    op='- '    smallest refused=5958 (MemoryError)

== C. purba, wheel from 781867ec, on the modules of probe 2
  m00.py  exit 2  0 cases  | 0 cases
  m01.py  exit 4  m01.py project error: SyntaxError: Invalid assignment target  | 0 cases; 1 project error
  m02.py  exit 2  0 cases  | 0 cases
  m03.py  exit 2  0 cases  | 0 cases
  m04.py  exit 2  0 cases  | 0 cases
  m05.py  exit 2  0 cases  | 0 cases
  m06.py  exit 2  0 cases  | 0 cases
  m07.py  exit 2  0 cases  | 0 cases
  m08.py  exit 2  0 cases  | 0 cases
  m09.py  exit 2  0 cases  | 0 cases
  m10.py  exit 2  0 cases  | 0 cases
  m11.py  exit 2  0 cases  | 0 cases
  m12.py  exit 2  0 cases  | 0 cases
  m13.py  exit 2  0 cases  | 0 cases
  m14.py  exit 2  0 cases  | 0 cases
  m15.py  exit 2  0 cases  | 0 cases
  m16.py  exit 2  0 cases  | 0 cases
  m17.py  exit 2  0 cases  | 0 cases

== E. ** counted in the chain
-            | TokenKind::Star => {
+            | TokenKind::Star | TokenKind::DoubleStar => {
$ cargo test -q -p purba-parsing --test parse
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
$ cargo test -q -p purba-command --test run
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
```

</details>

<details><summary>The scripts</summary>

```python
"""Rows that post pass 2 of PR 1199 named; CPython's words for each.

Usage: python -I probe3-1199.py <dir> [--write]
With --write, writes each module into <dir> as p<NN>.py. Without it, compiles each
module in <dir> and prints CPython's result for each.
"""

import pathlib
import sys

DEF = "def test_deep():\n    {}\n    assert 1 == 1\n"

ROWS = [
    ("y = -x3000, then not x3000", "y = " + "-" * 3000 + "not " * 3000 + "x\n"),
    ("y = [~x3000, then * x3000]", "y = [" + "~" * 3000 + "* " * 3000 + "x]\n"),
    ("y = a -, then not x5999", "y = a - " + "not " * 5999 + "x\n"),
    ("(-x5990 x)[0] = 1, in a def", DEF.format("(" + "-" * 5990 + "x)[0] = 1")),
    ("(-x5990 x).a = 1, in a def", DEF.format("(" + "-" * 5990 + "x).a = 1")),
    ("-x5999 x = 1, in a def", DEF.format("-" * 5999 + "x = 1")),
    ("lambda: x200000, then 201 (", "y = " + "lambda: " * 200000 + "x\nz = " + "(" * 201 + "1" + ")" * 201 + "\n"),
    ("y = [* *, then -x5998]", "y = [* *" + "-" * 5998 + "x]\n"),
    ("y = {**, then -x5999}", "y = {**" + "-" * 5999 + "x}\n"),
]

out = pathlib.Path(sys.argv[1])
if "--write" in sys.argv:
    out.mkdir(exist_ok=True)
    for i, (label, src) in enumerate(ROWS):
        (out / f"p{i:02}.py").write_text(src)
        print(f"p{i:02}.py  {label}")
    sys.exit(0)

print(sys.version.split()[0] + sys.abiflags)
for i, (label, _) in enumerate(ROWS):
    path = out / f"p{i:02}.py"
    try:
        compile(path.read_text(), str(path), "exec")
        r = "compiles"
    except (MemoryError, SyntaxError) as e:
        r = f"{type(e).__name__}: {getattr(e, 'msg', e)}"
        if isinstance(e, SyntaxError):
            r += f" {e.lineno}:{e.offset}"
    print(f"  p{i:02}.py  {r}")
```

```python
"""Find the smallest run of each unary operator that CPython's parser refuses."""

import sys

SHAPES = {
    "top  OPx = 1": lambda op, n: op * n + "x = 1\n",
    "top  y = OPx": lambda op, n: "y = " + op * n + "x\n",
    "def  OPx = 1": lambda op, n: "def test_deep():\n    " + op * n + "x = 1\n    assert 1 == 1\n",
    "top  y = (OPx)[0]": lambda op, n: "y = (" + op * n + "x)[0]\n",
}
OPS = {"-": "-", "+": "+", "~": "~", "not ": "not ", "- ": "- "}


def refused(src):
    try:
        compile(src, "m.py", "exec")
    except MemoryError:
        return "MemoryError"
    except SyntaxError as e:
        return None if "assign" in str(e) or "cannot" in str(e) else f"SyntaxError {e}"
    except RecursionError:
        return "RecursionError"
    return None


def smallest(op, shape):
    lo, hi = 1, 20000
    if not refused(shape(op, hi)):
        return None, None
    while lo < hi:
        mid = (lo + hi) // 2
        if refused(shape(op, mid)):
            hi = mid
        else:
            lo = mid + 1
    return lo, refused(shape(op, lo))


print(sys.version.split()[0], sys.abiflags)
for name, shape in SHAPES.items():
    for label, op in OPS.items():
        n, why = smallest(op, shape)
        print(f"  {name:20} op={label!r:7} smallest refused={n} ({why})")
```

```bash
#!/usr/bin/env bash
# Probe 3 of PR 1199. Parts:
#   A. the rows of probe3-1199.py on four CPython builds, and on purba's wheel
#      built from de5cd02b (222d914b changes only comments in crates/);
#   B. the smallest refused row of each operator (k1192.py), four builds;
#   C. purba's wheel from 781867ec (main before the change) on the modules of
#      probe 2 (m00-m17);
#   D. cargo clippy with a fourth arm of its own for Error::Overflow in run_with;
#   E. the Rust tests with ** counted in the chain.
set -u
S=<a scratch folder>
W=<the worktree of the pull request>
U=$HOME/.local/share/uv/python
P312=$U/cpython-3.12.14-linux-x86_64-gnu/bin/python3.12
BUILDS=("$P312" "$U/cpython-3.13.13-linux-x86_64-gnu/bin/python3.13"
  "$U/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14"
  "$U/cpython-3.14.10+freethreaded-linux-x86_64-gnu/bin/python3.14t")

run_purba() { # wheel venv, module
  "$1/bin/purba" "$2" >"$S/p3.out" 2>&1
  local code=$?
  echo "  $(basename "$2")  exit $code  $(grep -v '^$' "$S/p3.out" | head -1 | sed 's#.*/##')  | $(grep -v '^$' "$S/p3.out" | tail -1)"
}

echo "== A. the rows named by post pass 2"
D=$S/m3-1199
rm -rf "${D:?}"
"$P312" -I "$S/probe3-1199.py" "$D" --write
for b in "${BUILDS[@]}"; do "$b" -I "$S/probe3-1199.py" "$D"; done
echo "purba, wheel from de5cd02b"
for f in "$D"/p*.py; do run_purba "$S/probe1199/.venv-probe" "$f"; done

echo
echo "== B. the smallest row of each operator that CPython refuses"
for b in "${BUILDS[@]}"; do "$b" -I "$S/k1192.py"; done

echo
echo "== C. purba, wheel from 781867ec, on the modules of probe 2"
for f in "$S"/m2-1199/m0*.py "$S"/m2-1199/m1[0-7].py; do run_purba "$S/vmain1192" "$f"; done

C=$S/p3clone
rm -rf "${C:?}"
git clone -q --shared "$W" "$C"
cd "$C" || exit 1
git checkout -q 222d914b
mise trust -q . 2>/dev/null
LD_LIBRARY_PATH=$(mise exec -- python -c 'import sysconfig; print(sysconfig.get_config_var("LIBDIR"))')
export LD_LIBRARY_PATH

echo
echo "== D. a fourth arm of its own in run_with"
sed -i '102s/^/        Ok(Err(purba_parsing::Error::Overflow(error))) => {\n            let error = purba_execution::Error::project(error.to_string());\n            return stopped(report, \&path, \&error);\n        }\n/' crates/command/src/lib.rs
git diff -U0 | grep -E '^[-+] '
echo '$ cargo clippy -p purba-command'
mise exec -- cargo clippy -q -p purba-command 2>&1 | grep -E 'too many lines|^error' | head -3
git checkout -q crates

echo
echo "== E. ** counted in the chain"
L=$(grep -n '| TokenKind::Star => {' crates/parsing/src/lib.rs | cut -d: -f1)
sed -i "${L}s/| TokenKind::Star => {/| TokenKind::Star | TokenKind::DoubleStar => {/" crates/parsing/src/lib.rs
git diff -U0 | grep -E '^[-+] '
for t in "purba-parsing parse" "purba-command run"; do
  set -- $t
  echo "\$ cargo test -q -p $1 --test $2"
  mise exec -- cargo test -q -p "$1" --test "$2" 2>&1 | grep -E '^test result' | tail -1
done
git checkout -q crates
rm -f "$S/p3.out"
```

</details>

Assisted-by: Claude:claude-opus-5-5
