## Probe: two other judges of a syntax error that ruff passes, with its commands

This replaces [the first probe](https://github.com/kalonji-tools/purba/issues/1131#issuecomment-7062896989). That comment gave counts and timings with no command and no raw output, so it was not a [probe](https://github.com/kalonji-tools/purba/blob/54c3457e/CONTEXT.md#probe). It also held no line of CPython's words for `return 1`. This comment shows the commands, the head and the output of the same run, repeated at `54c3457e`, and adds the words of `return 1` and the two modules of the `try` row that the first corpus left out.

### The head and the sides

- **purba:** the `.py` files under `tests/` at `54c3457e`, 80 modules. The ruff crates are `ruff_python_parser`, `ruff_python_ast` and `ruff_text_size` 0.0.17, as in `Cargo.lock` at `54c3457e`. The crate's `.cargo_vcs_info.json` names ruff commit `5b27c1cc`.
- **ⓑ ruff's checker:** the crate `probe1131` parses each module with a target of 3.12, 3.13 or 3.14, then runs `SemanticSyntaxChecker`. 3.14t uses the target 3.14. The checker asks its caller through [`SemanticSyntaxContext`](https://github.com/astral-sh/ruff/blob/5b27c1ccfaa230fb195855f5cf3404a21e3379cd/crates/ruff_python_parser/src/semantic_errors.rs#L2540-L2651). [ruff's own test context](https://github.com/astral-sh/ruff/blob/5b27c1ccfaa230fb195855f5cf3404a21e3379cd/crates/ruff_python_parser/tests/fixtures.rs#L617-L719) answers 10 of its methods with a constant, such as `in_function_scope` and `in_loop_context`, which always say yes. So `probe1131` holds its own model of scopes, below.
- **ⓒ CPython:** `compile(source, path, "exec", dont_inherit=True)`, the fastest of 3, on CPython 3.12.15, 3.13.13, 3.14.4 and 3.14.10 free-threaded, from uv.
- **Corpora:** the 60 modules of the research's sections 4 and 4.1, written by `make_corpus.py`; purba's `tests/`; each CPython's own `Lib` with no `site-packages`, and the 46 to 53 support modules of `Lib/test` that nixpkgs ships. The research writes the annotated `global` as `global x\nx: int = 1`, which each CPython runs at module level, so the corpus puts it in a function.

### The commands

```
$ cargo build --release --offline --manifest-path probe1131/Cargo.toml
$ REF=54c3457e bash run.sh
$ python3.14 -I grid.py out
$ bash extra.sh
```

### The output of `grid.py`

Columns of the first block: corpus, CPython, CPython's verdict, the verdict of ruff and its checker, count. In the second block, each cell is CPython (`C` refuses) then ruff (`r` parser refuses, `k` checker refuses, `.` passes), for 3.12, 3.13, 3.14 and 3.14t. The words are 3.14's.

```
== verdicts: corpus, CPython, CPython verdict, ruff+checker verdict -> count
libtest	3.12	runs	passes	46
libtest	3.13	runs	passes	53
libtest	3.14	runs	passes	52
libtest	3.14t	runs	passes	52
purba	3.12	runs	passes	80
purba	3.13	runs	passes	80
purba	3.14	runs	passes	80
purba	3.14t	runs	passes	80
refused	3.12	refuses	checker-refuses	46
refused	3.12	refuses	passes	11
refused	3.12	runs	passes	3
refused	3.13	refuses	checker-refuses	45
refused	3.13	refuses	passes	11
refused	3.13	runs	checker-refuses	1
refused	3.13	runs	passes	3
refused	3.14	refuses	checker-refuses	47
refused	3.14	refuses	passes	11
refused	3.14	runs	checker-refuses	1
refused	3.14	runs	passes	1
refused	3.14t	refuses	checker-refuses	47
refused	3.14t	refuses	passes	11
refused	3.14t	runs	checker-refuses	1
refused	3.14t	runs	passes	1
stdlib	3.12	runs	passes	686
stdlib	3.13	runs	passes	633
stdlib	3.14	runs	passes	655
stdlib	3.14t	runs	passes	655

== refused corpus, per module (C = CPython refuses, r = ruff parser, k = checker, . = passes)
annotated_global             Ck Ck Ck Ck | SyntaxError: annotated name 'x' can't be global (annotated_global.py,  | annotated name `x` can't be global
assigned_before_global       Ck Ck Ck Ck | SyntaxError: name 'x' is assigned to before global declaration (assign | name `x` is used prior to global declaration
async_comp_in_def            Ck Ck Ck Ck | SyntaxError: asynchronous comprehension outside of an asynchronous fun | asynchronous comprehension outside of an asynchronous functi
async_with_in_def            Ck Ck Ck Ck | SyntaxError: 'async with' outside async function (async_with_in_def.py | `async with` outside of an asynchronous function
await_in_def                 Ck Ck Ck Ck | SyntaxError: 'await' outside async function (await_in_def.py, line 2) | `await` outside of an asynchronous function
await_module                 Ck Ck Ck Ck | SyntaxError: 'await' outside function (await_module.py, line 1) | `await` statement outside of a function
bare_except_not_last         C. C. C. C. | SyntaxError: default 'except:' must be last (bare_except_not_last.py,  | 
break_in_except_star         C. C. C. C. | SyntaxError: 'break', 'continue' and 'return' cannot appear in an exce | 
break_module                 Ck Ck Ck Ck | SyntaxError: 'break' outside loop (break_module.py, line 1) | `break` outside loop
case_attr_repeated           Ck Ck Ck Ck | SyntaxError: attribute name repeated in class pattern: a (case_attr_re | attribute name `a` repeated in class pattern
case_duplicate_key           Ck Ck Ck Ck | SyntaxError: mapping pattern checks duplicate key (1) (case_duplicate_ | mapping pattern checks duplicate key `1`
case_fstring                 C. C. C. C. | SyntaxError: patterns may only match literals and attribute lookups (c | 
case_irrefutable_first       Ck Ck Ck Ck | SyntaxError: name capture 'y' makes remaining patterns unreachable (ca | name capture `y` makes remaining patterns unreachable
case_name_twice              Ck Ck Ck Ck | SyntaxError: multiple assignments to name 'a' in pattern (case_name_tw | multiple assignments to name `a` in pattern
case_or_binds_differ         Ck Ck Ck Ck | SyntaxError: alternative patterns bind different names (case_or_binds_ | alternative patterns bind different names
case_two_stars               Ck Ck Ck Ck | SyntaxError: multiple starred names in sequence pattern (case_two_star | multiple starred names in sequence pattern
continue_in_def              Ck Ck Ck Ck | SyntaxError: 'continue' not properly in loop (continue_in_def.py, line | `continue` outside loop
debug_assign                 Ck Ck Ck Ck | SyntaxError: cannot assign to __debug__ (debug_assign.py, line 1) | cannot assign to `__debug__`
debug_import_as              Ck Ck Ck Ck | SyntaxError: cannot assign to __debug__ (debug_import_as.py, line 1) | cannot assign to `__debug__`
debug_keyword                C. C. C. C. | SyntaxError: cannot assign to __debug__ (debug_keyword.py, line 1) | 
debug_param                  Ck Ck Ck Ck | SyntaxError: cannot assign to __debug__ (debug_param.py, line 1) | cannot assign to `__debug__`
duplicate_argument           Ck Ck Ck Ck | SyntaxError: duplicate argument 'a' in function definition (duplicate_ | Duplicate parameter "a"
duplicate_type_param         Ck Ck Ck Ck | SyntaxError: duplicate type parameter 'T' (duplicate_type_param.py, li | duplicate type parameter
future_after_bytes_doc       Ck Ck Ck Ck | SyntaxError: from __future__ imports must occur at the beginning of th | __future__ imports must be at the top of the file
future_braces                Ck Ck Ck Ck | SyntaxError: not a chance (future_braces.py, line 1) | Future feature `braces` is not defined
future_late_import           Ck Ck Ck Ck | SyntaxError: from __future__ imports must occur at the beginning of th | __future__ imports must be at the top of the file
future_unknown               Ck Ck Ck Ck | SyntaxError: future feature nope is not defined (future_unknown.py, li | Future feature `nope` is not defined
import_star_in_def           Ck Ck Ck Ck | SyntaxError: import * only allowed at module level (import_star_in_def | `from os import *` only allowed at module level
keyword_repeated             Ck Ck Ck Ck | SyntaxError: keyword argument repeated: a (keyword_repeated.py, line 1 | Duplicate keyword argument `a`
nonlocal_module              Ck Ck Ck Ck | SyntaxError: nonlocal declaration not allowed at module level (nonloca | nonlocal declaration not allowed at module level
nonlocal_no_binding          Ck Ck Ck Ck | SyntaxError: no binding for nonlocal 'x' found (nonlocal_no_binding.py | no binding for nonlocal `x` found
param_and_global             Ck Ck Ck Ck | SyntaxError: name 'x' is parameter and global (param_and_global.py, li | name `x` cannot refer to a parameter and a global variable
return_module                Ck Ck Ck Ck | SyntaxError: 'return' outside function (return_module.py, line 1) | `return` statement outside of a function
return_value_async_gen       Ck Ck Ck Ck | SyntaxError: 'return' with value in async generator (return_value_asyn | `return` with value in async generator
size_100000_terms            C. C. C. C. | RecursionError: Stack overflow (used 8148 kB) during compilation | 
size_10000_attr              C. C. .. .. |  | 
size_22_nested_for           C. C. C. C. | SyntaxError: too many statically nested blocks (size_22_nested_for.py, | 
size_5967_unary_minus        C. C. C. C. | MemoryError: Parser stack overflowed - Python source too complex to pa | 
size_int_4301_digits         C. C. C. C. | SyntaxError: Exceeds the limit (4300 digits) for integer string conver | 
size_star_unpack_256         C. C. C. C. | SyntaxError: too many expressions in star-unpacking assignment (size_s | 
star_in_fstring              C. C. C. C. | SyntaxError: can't use starred expression here (star_in_fstring.py, li | 
star_single_target           Ck Ck Ck Ck | SyntaxError: starred assignment target must be in a list or tuple (sta | starred assignment target must be in a list or tuple
star_two_in_target           Ck Ck Ck Ck | SyntaxError: multiple starred expressions in assignment (star_two_in_t | Two starred expressions in assignment
star_value                   Ck Ck Ck Ck | SyntaxError: can't use starred expression here (star_value.py, line 1) | Starred expression cannot be used here
v_await_class_annotation     Ck Ck Ck Ck | SyntaxError: await expression cannot be used within an annotation (v_a | await expression cannot be used within a type annotation
v_del_attr_debug             .. .. C. C. | SyntaxError: cannot delete __debug__ (v_del_attr_debug.py, line 1) | 
v_relative_future_braces     Ck .k .k .k |  | Future feature `braces` is not defined
v_typevar_default_order      Ck Ck Ck Ck | SyntaxError: non-default type parameter 'U' follows default type param | non default type parameter `U` follows default type paramete
v_walrus_in_annotation       .. .. Ck Ck | SyntaxError: named expression cannot be used within an annotation (v_w | named expression cannot be used within a type annotation
v_walrus_typevar_default     Ck Ck Ck Ck | SyntaxError: named expression cannot be used within a TypeVar default  | named expression cannot be used within a TypeVar default
v_yield_in_annotation        .. .. Ck Ck | SyntaxError: yield expression cannot be used within an annotation (v_y | yield expression cannot be used within a type annotation
walrus_class_comp            Ck Ck Ck Ck | SyntaxError: assignment expression within a comprehension cannot be us | assignment expression within a comprehension cannot be used 
walrus_generic_base          Ck Ck Ck Ck | SyntaxError: named expression cannot be used within the definition of  | named expression cannot be used within a generic definition
walrus_in_iterable           Ck Ck Ck Ck | SyntaxError: assignment expression cannot be used in a comprehension i | assignment expression cannot be used in a comprehension iter
walrus_rebind_iter           Ck Ck Ck Ck | SyntaxError: assignment expression cannot rebind comprehension iterati | assignment expression cannot rebind comprehension variable
walrus_type_alias            Ck Ck Ck Ck | SyntaxError: named expression cannot be used within a type alias (walr | named expression cannot be used within a type alias
walrus_typevar_bound         Ck Ck Ck Ck | SyntaxError: named expression cannot be used within a TypeVar bound (w | named expression cannot be used within a TypeVar bound
yield_from_async             Ck Ck Ck Ck | SyntaxError: 'yield from' inside async function (yield_from_async.py,  | `yield from` statement in async function; use `async for` in
yield_in_listcomp            Ck Ck Ck Ck | SyntaxError: 'yield' inside list comprehension (yield_in_listcomp.py,  | `yield` statement outside of a function
yield_module                 Ck Ck Ck Ck | SyntaxError: 'yield' outside function (yield_module.py, line 1) | `yield` statement outside of a function

== false refusals: CPython runs, ruff+checker refuses
3.13 checker-refuses refused/v_relative_future_braces.py | Future feature `braces` is not defined
3.14 checker-refuses refused/v_relative_future_braces.py | Future feature `braces` is not defined
3.14t checker-refuses refused/v_relative_future_braces.py | Future feature `braces` is not defined

== compile() time of modules CPython runs, purba tests/ and stdlib (microseconds)
3.12	purba	n=80	median=14.0	p90=77	max=193	total_ms=2.3	median_bytes=137.5
3.12	stdlib	n=686	median=438.0	p90=2907	max=13575	total_ms=753.6	median_bytes=7532.0
3.12	libtest	n=46	median=554.5	p90=2101	max=7182	total_ms=40.4	median_bytes=5409.0
3.13	purba	n=80	median=14.0	p90=78	max=199	total_ms=2.3	median_bytes=137.5
3.13	stdlib	n=633	median=500	p90=3180	max=14370	total_ms=753.0	median_bytes=8810
3.13	libtest	n=53	median=584	p90=2148	max=7872	total_ms=46.2	median_bytes=6351
3.14	purba	n=80	median=19.0	p90=89	max=388	total_ms=3.4	median_bytes=137.5
3.14	stdlib	n=655	median=592	p90=3684	max=16199	total_ms=893.5	median_bytes=9023
3.14	libtest	n=52	median=712.5	p90=2531	max=10888	total_ms=57.5	median_bytes=6375.5
3.14t	purba	n=80	median=19.5	p90=98	max=563	total_ms=3.4	median_bytes=137.5
3.14t	stdlib	n=655	median=603	p90=3910	max=17711	total_ms=930.1	median_bytes=9259
3.14t	libtest	n=52	median=744.5	p90=2622	max=11325	total_ms=60.5	median_bytes=6375.5
```

### CPython's words for `return 1`, from `out/cpython.tsv`

```
3.12	refuses	SyntaxError: 'return' outside function (return_module.py, line 1)
3.13	refuses	SyntaxError: 'return' outside function (return_module.py, line 1)
3.14	refuses	SyntaxError: 'return' outside function (return_module.py, line 1)
3.14t	refuses	SyntaxError: 'return' outside function (return_module.py, line 1)
```

### The output of `extra.sh`

```
continue_in_except_star.py	3.12	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (continue_in_except_star.py, line 5)
return_in_except_star.py	3.12	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (return_in_except_star.py, line 5)
continue_in_except_star.py	3.13	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (continue_in_except_star.py, line 5)
return_in_except_star.py	3.13	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (return_in_except_star.py, line 5)
continue_in_except_star.py	3.14	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (continue_in_except_star.py, line 5)
return_in_except_star.py	3.14	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (return_in_except_star.py, line 5)
continue_in_except_star.py	3.14t	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (continue_in_except_star.py, line 5)
return_in_except_star.py	3.14t	refuses	SyntaxError: 'break', 'continue' and 'return' cannot appear in an except* block (return_in_except_star.py, line 5)
continue_in_except_star.py	3.12	passes	
return_in_except_star.py	3.12	passes	
continue_in_except_star.py	3.13	passes	
return_in_except_star.py	3.13	passes	
continue_in_except_star.py	3.14	passes	
return_in_except_star.py	3.14	passes	
```

<details><summary>The sources</summary>

`run.sh`

```bash
#!/usr/bin/env bash
# Runs both sides on three corpora, for each supported CPython.
#   refused: the research's sections 4 and 4.1 (ruff parses, CPython refuses)
#   purba:   every .py under purba's tests/ at $REF (default 54c3457e)
#   stdlib:  each CPython's own Lib (incl. Lib/test), judged against that CPython
set -euo pipefail
S=$(cd "$(dirname "$0")" && pwd)
U=$HOME/.local/share/uv/python
PURBA=/home/snregales/Projects/kalonji-tools/purba
BIN=$S/target/release/probe1131
OUT=$S/out
mkdir -p "$OUT"
: > "$OUT/cpython.tsv"
: > "$OUT/ruff.tsv"

"$U/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14" -I "$S/make_corpus.py" "$S/corpus/refused"
rm -rf "$S/corpus/purba"
mkdir -p "$S/corpus/purba"
git -C "$PURBA" archive "${REF:=54c3457e}" tests | tar -x -C "$S/corpus/purba"

N=/nix/store
T312=$N/h3q2g9wq4x3q84164qsfm3lz5djj0bf3-python3-3.12.13/lib/python3.12/test
T313=$N/kp6p38x6zb21n7gdlnp9nsm2aagq7sg2-python3-3.13.17/lib/python3.13/test
T314=$N/bya4ansy58az5133kryqp2cvrxbnz8qy-python3-3.14.10/lib/python3.14/test
run() { # tag target python libdir testdir (uv's builds hold no Lib/test; nixpkgs' do)
  local tag=$1 target=$2 py=$3 lib=$4 tests=$5
  find "$S/corpus/refused" "$S/corpus/purba" -name '*.py' | sort > "$OUT/files-$tag.txt"
  find "$lib" "$tests" -name '*.py' -not -path '*/site-packages/*' | sort >> "$OUT/files-$tag.txt"
  "$py" -I "$S/cpython.py" "$tag" < "$OUT/files-$tag.txt" >> "$OUT/cpython.tsv"
  sed "s/\t$target\t/\t$tag\t/" < <("$BIN" "$target" < "$OUT/files-$tag.txt") >> "$OUT/ruff.tsv"
}
run 3.12 3.12 "$U/cpython-3.12.15-linux-x86_64-gnu/bin/python3.12" "$U/cpython-3.12.15-linux-x86_64-gnu/lib/python3.12" "$T312"
run 3.13 3.13 "$U/cpython-3.13.13-linux-x86_64-gnu/bin/python3.13" "$U/cpython-3.13.13-linux-x86_64-gnu/lib/python3.13" "$T313"
run 3.14 3.14 "$U/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14" "$U/cpython-3.14.4-linux-x86_64-gnu/lib/python3.14" "$T314"
run 3.14t 3.14 "$U/cpython-3.14.10+freethreaded-linux-x86_64-gnu/bin/python3.14t" "$U/cpython-3.14.10+freethreaded-linux-x86_64-gnu/lib/python3.14t" "$T314"
wc -l "$OUT"/*.tsv
```

`make_corpus.py`

```python
"""Writes one file per module of the research's sections 4 and 4.1 into corpus/refused/.

Each module is one that ruff's parser passes and at least one supported CPython
refuses, as research/parsing-ruff-and-cpython.md (25249e34) lists them.
"""
import os
import sys

out = sys.argv[1]

MODULES = {
    # 4: scope of return, break, continue
    "return_module": "return 1\n",
    "break_module": "break\n",
    "continue_in_def": "def f():\n    continue\n",
    # yield and await scope
    "yield_module": "yield 1\n",
    "await_module": "await x\n",
    "await_in_def": "def f():\n    await x\n",
    "yield_in_listcomp": "def f():\n    return [(yield) for x in y]\n",
    # async forms outside async def
    "async_with_in_def": "def f():\n    async with x: pass\n",
    "async_comp_in_def": "def f():\n    return [x async for x in y]\n",
    # generators
    "yield_from_async": "async def f():\n    yield from x\n",
    "return_value_async_gen": "async def f():\n    yield 1\n    return 2\n",
    # global and nonlocal
    "nonlocal_module": "nonlocal x\n",
    "nonlocal_no_binding": "def f():\n    nonlocal x\n",
    "param_and_global": "def f(x):\n    global x\n",
    "assigned_before_global": "def f():\n    x = 1\n    global x\n",
    # the research writes `global x\nx: int = 1\n`, which every CPython runs at module level
    "annotated_global": "def f():\n    global x\n    x: int = 1\n",
    # import *
    "import_star_in_def": "def f():\n    from os import *\n",
    # duplicates
    "duplicate_argument": "def f(a, a): pass\n",
    "keyword_repeated": "f(a=1, a=2)\n",
    "duplicate_type_param": "def f[T, T](): pass\n",
    # := in comprehensions
    "walrus_rebind_iter": "[i := 0 for i in range(3)]\n",
    "walrus_in_iterable": "[i for i in (y := [1])]\n",
    "walrus_class_comp": "class C:\n    x = [(y := i) for i in z]\n",
    # annotation scopes
    "walrus_type_alias": "type A = (x := int)\n",
    "walrus_typevar_bound": "def f[T: (x := int)](): pass\n",
    "walrus_generic_base": "class C[T]((x := object)): pass\n",
    # writes to __debug__
    "debug_assign": "__debug__ = 1\n",
    "debug_param": "def f(__debug__): pass\n",
    "debug_import_as": "import os as __debug__\n",
    "debug_keyword": "f(__debug__=1)\n",
    # star expressions
    "star_single_target": "*a = b\n",
    "star_two_in_target": "a, *b, *c = d\n",
    "star_value": "x = *a\n",
    "star_in_fstring": 'x = f"{*a}"\n',
    # __future__
    "future_late_import": "import os\nfrom __future__ import annotations\n",
    "future_after_bytes_doc": 'b"doc"\nfrom __future__ import annotations\n',
    "future_unknown": "from __future__ import nope\n",
    "future_braces": "from __future__ import braces\n",
    # match
    "case_irrefutable_first": "match x:\n    case y:\n        pass\n    case 1:\n        pass\n",
    "case_name_twice": "match x:\n    case [a, a]:\n        pass\n",
    "case_or_binds_differ": "match x:\n    case [a] | (b,):\n        pass\n",
    "case_duplicate_key": "match x:\n    case {1: a, 1: b}:\n        pass\n",
    "case_attr_repeated": "match x:\n    case C(a=1, a=2):\n        pass\n",
    "case_two_stars": "match x:\n    case [*a, *b]:\n        pass\n",
    "case_fstring": "match x:\n    case f'x':\n        pass\n",
    # try
    "bare_except_not_last": "try:\n    pass\nexcept:\n    pass\nexcept E:\n    pass\n",
    "break_in_except_star": "for i in x:\n    try:\n        pass\n    except* E:\n        break\n",
    # rows that differ by version
    "v_yield_in_annotation": "def g():\n    def f(x: (yield)): pass\n",
    "v_walrus_in_annotation": "x: (y := int) = 1\n",
    "v_del_attr_debug": "del x.__debug__\n",
    "v_typevar_default_order": "def f[T = int, U](): pass\n",
    "v_walrus_typevar_default": "def f[T = (x := int)](): pass\n",
    "v_relative_future_braces": "from .__future__ import braces\n",
    "v_await_class_annotation": "async def g():\n    class C:\n        x: (await y)\n",
    # 4.1 size limits
    "size_int_4301_digits": "x = " + "1" * 4301 + "\n",
    "size_22_nested_for": "".join("    " * i + f"for a{i} in b:\n" for i in range(22)) + "    " * 22 + "pass\n",
    "size_star_unpack_256": "a0" + "".join(f", a{i}" for i in range(1, 256)) + ", *b = c\n",
    "size_5967_unary_minus": "x = " + "-" * 5967 + "1\n",
    "size_10000_attr": "x = a" + ".b" * 10000 + "\n",
    "size_100000_terms": "x = " + "+".join(["1"] * 100000) + "\n",
}

os.makedirs(out, exist_ok=True)
for name, source in MODULES.items():
    with open(os.path.join(out, name + ".py"), "w", encoding="utf-8") as f:
        f.write(source)
print(len(MODULES), "modules")
```

`cpython.py`

```python
"""Compiles each file named on stdin, as importlib does, and prints one TSV row.

Row: path, version, runs|refuses, microseconds of the fastest of 3 compiles,
bytes, CPython's words.
"""
import sys
import time

tag = sys.argv[1]
for line in sys.stdin:
    path = line.rstrip("\n")
    with open(path, "rb") as f:
        source = f.read()
    best = None
    verdict, words = "runs", ""
    for _ in range(3):
        start = time.perf_counter()
        try:
            compile(source, path, "exec", dont_inherit=True)
        except (SyntaxError, ValueError, MemoryError, RecursionError) as error:
            verdict = "refuses"
            words = f"{type(error).__name__}: {error}".replace("\t", " ").replace("\n", " ")
            break
        spent = time.perf_counter() - start
        best = spent if best is None else min(best, spent)
    micros = "" if best is None else str(round(best * 1e6))
    print(f"{path}\t{tag}\t{verdict}\t{micros}\t{len(source)}\t{words[:160]}")
```

`grid.py`

```python
"""Joins out/cpython.tsv and out/ruff.tsv, and prints the probe's grid."""
import collections
import statistics
import sys

out = sys.argv[1]
cp = {}
for line in open(f"{out}/cpython.tsv", encoding="utf-8"):
    path, tag, verdict, micros, size, words = line.rstrip("\n").split("\t")
    cp[path, tag] = (verdict, int(micros) if micros else None, int(size), words)
rf = {}
for line in open(f"{out}/ruff.tsv", encoding="utf-8"):
    path, tag, verdict, words = line.rstrip("\n").split("\t")
    rf[path, tag] = (verdict, words)
assert cp.keys() == rf.keys(), "both sides judged the same files"


def corpus(path):
    for name in ("refused", "purba"):
        if f"/corpus/{name}/" in path:
            return name
    return "libtest" if "/nix/store/" in path else "stdlib"


tags = ["3.12", "3.13", "3.14", "3.14t"]
cells = collections.Counter()
for (path, tag), (cv, *_ ) in cp.items():
    cells[corpus(path), tag, cv, rf[path, tag][0]] += 1

print("== verdicts: corpus, CPython, CPython verdict, ruff+checker verdict -> count")
for key in sorted(cells):
    print("\t".join(key), cells[key], sep="\t")

print("\n== refused corpus, per module (C = CPython refuses, r = ruff parser, k = checker, . = passes)")
names = sorted({p for (p, t) in cp if corpus(p) == "refused"})
for p in names:
    row = []
    for t in tags:
        c = "C" if cp[p, t][0] == "refuses" else "."
        r = {"parse-refuses": "r", "checker-refuses": "k", "passes": ".", "not-utf8": "u"}[rf[p, t][0]]
        row.append(c + r)
    print(p.rsplit("/", 1)[1][:-3].ljust(28), " ".join(row), "|", cp[p, "3.14"][3][:70], "|", rf[p, "3.14"][1][:60])

print("\n== false refusals: CPython runs, ruff+checker refuses")
for (p, t), (cv, *_ ) in sorted(cp.items()):
    v, w = rf[p, t]
    if cv == "runs" and v != "passes":
        print(t, v, p.split("/corpus/")[-1] if "/corpus/" in p else p.split("/lib/")[-1], "|", w[:90])

print("\n== compile() time of modules CPython runs, purba tests/ and stdlib (microseconds)")
for t in tags:
    for name in ("purba", "stdlib", "libtest"):
        times = [m for (p, tt), (cv, m, s, w) in cp.items() if tt == t and cv == "runs" and corpus(p) == name and m]
        sizes = [s for (p, tt), (cv, m, s, w) in cp.items() if tt == t and cv == "runs" and corpus(p) == name and m]
        if times:
            print(t, name, f"n={len(times)}", f"median={statistics.median(times)}",
                  f"p90={sorted(times)[int(len(times)*0.9)]}", f"max={max(times)}",
                  f"total_ms={sum(times)/1000:.1f}", f"median_bytes={statistics.median(sizes)}", sep="\t")
```

`extra.sh`

```bash
#!/usr/bin/env bash
# The two modules of the research's `try` row that the first corpus left out:
# `continue` and `return` in `except*`. Both sides, on each CPython.
set -euo pipefail
S=$(cd "$(dirname "$0")" && pwd)
U=$HOME/.local/share/uv/python
X=$S/extra
mkdir -p "$X"
printf 'for i in x:\n    try:\n        pass\n    except* E:\n        continue\n' >"$X/continue_in_except_star.py"
printf 'def f():\n    try:\n        pass\n    except* E:\n        return\n' >"$X/return_in_except_star.py"
ls "$X"/*.py >"$X/files.txt"
while read -r tag py; do
  "$U/$py" -I "$S/cpython.py" "$tag" <"$X/files.txt" | cut -f1,2,3,6
done <<'PYTHONS'
3.12 cpython-3.12.15-linux-x86_64-gnu/bin/python3.12
3.13 cpython-3.13.13-linux-x86_64-gnu/bin/python3.13
3.14 cpython-3.14.4-linux-x86_64-gnu/bin/python3.14
3.14t cpython-3.14.10+freethreaded-linux-x86_64-gnu/bin/python3.14t
PYTHONS
for target in 3.12 3.13 3.14; do
  "$S/target/release/probe1131" "$target" <"$X/files.txt"
done
```

`Cargo.toml`

```toml
[package]
name = "probe1131"
version = "0.0.0"
edition = "2021"
[dependencies]
ruff_python_ast = "=0.0.17"
ruff_python_parser = "=0.0.17"
ruff_text_size = "=0.0.17"
[profile.release]
debug = false
[workspace]
```

`src/main.rs`

```rust
//! Option ⓑ of "Which part speaks for a syntax error that ruff passes and
//! CPython refuses?": ruff's parser, then ruff's `SemanticSyntaxChecker` with a
//! scope context written for this probe.
//!
//! Reads paths on stdin. Args: the target, `3.12`, `3.13` or `3.14`.
//! Prints `path<TAB>target<TAB>verdict<TAB>words`, where the verdict is
//! `not-utf8`, `parse-refuses`, `checker-refuses` or `passes`.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::BufRead;

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, Expr, PySourceType, PythonVersion, Stmt};
use ruff_python_parser::semantic_errors::{
    LazyImportContext, SemanticSyntaxChecker, SemanticSyntaxContext, SemanticSyntaxError,
};
use ruff_python_parser::{parse_unchecked, ParseOptions};
use ruff_text_size::{Ranged, TextRange};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Module,
    Function { is_async: bool },
    Lambda,
    Class,
    Comprehension { is_async: bool, generator: bool },
}

struct Scope {
    kind: Kind,
    loops: u32,
    globals: HashMap<String, TextRange>,
    params: Option<ast::Parameters>,
    bound: HashSet<String>,
}

impl Scope {
    fn new(kind: Kind, body: &[Stmt], params: Option<ast::Parameters>) -> Self {
        let mut collector = Collector::default();
        for stmt in body {
            collector.visit_stmt(stmt);
        }
        Self {
            kind,
            loops: 0,
            globals: collector.globals,
            params,
            bound: collector.bound,
        }
    }
}

/// The names that a body binds and declares global, outside nested scopes.
#[derive(Default)]
struct Collector {
    globals: HashMap<String, TextRange>,
    bound: HashSet<String>,
}

impl<'a> Visitor<'a> for Collector {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(def) => {
                self.bound.insert(def.name.to_string());
            }
            Stmt::ClassDef(class) => {
                self.bound.insert(class.name.to_string());
            }
            Stmt::Global(global) => {
                for name in &global.names {
                    self.globals.entry(name.to_string()).or_insert(global.range);
                }
            }
            Stmt::Nonlocal(nonlocal) => {
                for name in &nonlocal.names {
                    self.bound.insert(name.to_string());
                }
            }
            Stmt::Import(import) => {
                for alias in &import.names {
                    let name = alias.asname.as_ref().map_or_else(
                        || alias.name.split('.').next().unwrap_or_default().to_owned(),
                        ToString::to_string,
                    );
                    self.bound.insert(name);
                }
            }
            Stmt::ImportFrom(import) => {
                for alias in &import.names {
                    let name = alias.asname.as_ref().unwrap_or(&alias.name);
                    self.bound.insert(name.to_string());
                }
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Lambda(_)
            | Expr::ListComp(_)
            | Expr::SetComp(_)
            | Expr::DictComp(_)
            | Expr::Generator(_) => {}
            Expr::Name(name) if !name.ctx.is_load() => {
                self.bound.insert(name.id.to_string());
            }
            _ => visitor::walk_expr(self, expr),
        }
    }

    fn visit_except_handler(&mut self, handler: &'a ast::ExceptHandler) {
        let ast::ExceptHandler::ExceptHandler(inner) = handler;
        if let Some(name) = &inner.name {
            self.bound.insert(name.to_string());
        }
        visitor::walk_except_handler(self, handler);
    }

    fn visit_pattern(&mut self, pattern: &'a ast::Pattern) {
        match pattern {
            ast::Pattern::MatchAs(ast::PatternMatchAs { name: Some(name), .. })
            | ast::Pattern::MatchStar(ast::PatternMatchStar { name: Some(name), .. }) => {
                self.bound.insert(name.to_string());
            }
            ast::Pattern::MatchMapping(ast::PatternMatchMapping { rest: Some(name), .. }) => {
                self.bound.insert(name.to_string());
            }
            _ => {}
        }
        visitor::walk_pattern(self, pattern);
    }
}

struct Check<'a> {
    checker: SemanticSyntaxChecker,
    errors: RefCell<Vec<SemanticSyntaxError>>,
    version: PythonVersion,
    source: &'a str,
    scopes: Vec<Scope>,
    in_try: bool,
}

impl Check<'_> {
    fn with_checker(&mut self, f: impl FnOnce(&mut SemanticSyntaxChecker, &Self)) {
        let mut checker = std::mem::take(&mut self.checker);
        f(&mut checker, self);
        self.checker = checker;
    }

    fn last(&self) -> &Scope {
        self.scopes.last().expect("the module scope stays")
    }
}

impl SemanticSyntaxContext for Check<'_> {
    fn future_annotations_or_stub(&self) -> bool {
        false
    }

    fn lazy_import_context(&self) -> Option<LazyImportContext> {
        match self.last().kind {
            Kind::Function { .. } | Kind::Lambda => return Some(LazyImportContext::Function),
            Kind::Class => return Some(LazyImportContext::Class),
            _ => {}
        }
        self.in_try.then_some(LazyImportContext::TryExceptBlocks)
    }

    fn python_version(&self) -> PythonVersion {
        self.version
    }

    fn source(&self) -> &str {
        self.source
    }

    fn global(&self, name: &str) -> Option<TextRange> {
        self.last().globals.get(name).copied()
    }

    fn has_nonlocal_binding(&self, name: &str) -> bool {
        for scope in self.scopes.iter().rev().skip(1) {
            match scope.kind {
                Kind::Function { .. } | Kind::Lambda => {
                    let param = scope.params.as_ref().is_some_and(|p| p.includes(name));
                    if (param || scope.bound.contains(name)) && !scope.globals.contains_key(name) {
                        return true;
                    }
                }
                Kind::Module => return false,
                Kind::Class | Kind::Comprehension { .. } => {}
            }
        }
        false
    }

    fn in_async_context(&self) -> bool {
        for scope in self.scopes.iter().rev() {
            match scope.kind {
                Kind::Comprehension { .. } => {}
                Kind::Function { is_async } => return is_async,
                _ => return false,
            }
        }
        false
    }

    fn in_await_allowed_context(&self) -> bool {
        for scope in self.scopes.iter().rev() {
            match scope.kind {
                Kind::Function { .. } | Kind::Lambda => return true,
                Kind::Comprehension { .. } => {}
                Kind::Class | Kind::Module => return false,
            }
        }
        false
    }

    fn in_yield_allowed_context(&self) -> bool {
        matches!(self.last().kind, Kind::Function { .. } | Kind::Lambda)
    }

    fn in_sync_comprehension(&self) -> bool {
        self.scopes.iter().any(|scope| {
            matches!(scope.kind, Kind::Comprehension { is_async: false, generator: false })
        })
    }

    fn in_class_body_comprehension(&self) -> bool {
        for scope in self.scopes.iter().rev() {
            match scope.kind {
                Kind::Comprehension { .. } => {}
                Kind::Class => return true,
                _ => return false,
            }
        }
        false
    }

    fn in_module_scope(&self) -> bool {
        self.scopes.len() == 1
    }

    fn in_function_scope(&self) -> bool {
        matches!(self.last().kind, Kind::Function { .. })
    }

    fn in_generator_context(&self) -> bool {
        for scope in self.scopes.iter().rev() {
            match scope.kind {
                Kind::Comprehension { generator: true, .. } => return true,
                Kind::Comprehension { .. } => {}
                _ => return false,
            }
        }
        false
    }

    fn in_notebook(&self) -> bool {
        false
    }

    fn report_semantic_error(&self, error: SemanticSyntaxError) {
        self.errors.borrow_mut().push(error);
    }

    fn in_loop_context(&self) -> bool {
        self.last().loops > 0
    }

    fn is_bound_parameter(&self, name: &str) -> bool {
        self.last().params.as_ref().is_some_and(|p| p.includes(name))
    }
}

impl<'a> Visitor<'a> for Check<'_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        self.with_checker(|checker, context| checker.visit_stmt(stmt, context));
        match stmt {
            Stmt::ClassDef(class) => {
                for decorator in &class.decorator_list {
                    self.visit_decorator(decorator);
                }
                if let Some(type_params) = &class.type_params {
                    self.visit_type_params(type_params);
                }
                if let Some(arguments) = &class.arguments {
                    self.visit_arguments(arguments);
                }
                self.scopes.push(Scope::new(Kind::Class, &class.body, None));
                self.visit_body(&class.body);
                self.scopes.pop();
            }
            Stmt::FunctionDef(def) => {
                let kind = Kind::Function { is_async: def.is_async };
                self.scopes
                    .push(Scope::new(kind, &def.body, Some((*def.parameters).clone())));
                visitor::walk_stmt(self, stmt);
                self.scopes.pop();
            }
            Stmt::For(ast::StmtFor { target, iter, body, orelse, .. }) => {
                self.visit_expr(iter);
                self.visit_expr(target);
                self.scopes.last_mut().expect("scope").loops += 1;
                self.visit_body(body);
                self.scopes.last_mut().expect("scope").loops -= 1;
                self.visit_body(orelse);
            }
            Stmt::While(ast::StmtWhile { test, body, orelse, .. }) => {
                self.visit_expr(test);
                self.scopes.last_mut().expect("scope").loops += 1;
                self.visit_body(body);
                self.scopes.last_mut().expect("scope").loops -= 1;
                self.visit_body(orelse);
            }
            Stmt::Try(_) => {
                let was = std::mem::replace(&mut self.in_try, true);
                visitor::walk_stmt(self, stmt);
                self.in_try = was;
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        self.with_checker(|checker, context| checker.visit_expr(expr, context));
        match expr {
            Expr::Lambda(lambda) => {
                let params = lambda.parameters.as_deref().cloned();
                let mut scope = Scope::new(Kind::Lambda, &[], params);
                scope.loops = 0;
                self.scopes.push(scope);
                visitor::walk_expr(self, expr);
                self.scopes.pop();
            }
            Expr::ListComp(ast::ExprListComp { elt, generators, .. })
            | Expr::SetComp(ast::ExprSetComp { elt, generators, .. }) => {
                self.comprehension(generators, false, |me| me.visit_expr(elt));
            }
            Expr::Generator(ast::ExprGenerator { elt, generators, .. }) => {
                self.comprehension(generators, true, |me| me.visit_expr(elt));
            }
            Expr::DictComp(ast::ExprDictComp { key, value, generators, .. }) => {
                self.comprehension(generators, false, |me| {
                    if let Some(key) = key {
                        me.visit_expr(key);
                    }
                    me.visit_expr(value);
                });
            }
            _ => visitor::walk_expr(self, expr),
        }
    }
}

impl Check<'_> {
    fn comprehension(
        &mut self,
        generators: &[ast::Comprehension],
        generator: bool,
        body: impl FnOnce(&mut Self),
    ) {
        for comprehension in generators {
            self.visit_comprehension(comprehension);
        }
        let is_async = generators.iter().any(|g| g.is_async);
        let mut scope = Scope::new(Kind::Comprehension { is_async, generator }, &[], None);
        scope.loops = 0;
        self.scopes.push(scope);
        body(self);
        self.scopes.pop();
    }
}

fn main() {
    let target = std::env::args().nth(1).expect("a target");
    let version = match target.as_str() {
        "3.12" => PythonVersion::PY312,
        "3.13" => PythonVersion::PY313,
        "3.14" => PythonVersion::PY314,
        other => panic!("unknown target {other}"),
    };
    for line in std::io::stdin().lock().lines() {
        let path = line.expect("a line");
        let bytes = std::fs::read(&path).expect("a file");
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes).to_vec();
        let Ok(source) = String::from_utf8(bytes) else {
            println!("{path}\t{target}\tnot-utf8\t");
            continue;
        };
        // ruff's own drop of a deep tree can overflow the stack (a recorded fact);
        // run each module on a thread with a large stack.
        let (verdict, words) = std::thread::Builder::new()
            .stack_size(512 << 20)
            .spawn(move || judge(&source, version))
            .expect("a thread")
            .join()
            .expect("no panic");
        println!("{path}\t{target}\t{verdict}\t{}", words.replace(['\t', '\n'], " "));
    }
}

fn judge(source: &str, version: PythonVersion) -> (&'static str, String) {
    let options = ParseOptions::from(PySourceType::Python).with_target_version(version);
    let parsed = parse_unchecked(source, options);
    if let Some(error) = parsed.errors().first() {
        return ("parse-refuses", error.error.to_string());
    }
    let ast::Mod::Module(module) = parsed.syntax() else {
        unreachable!("a module");
    };
    let mut check = Check {
        checker: SemanticSyntaxChecker::new(),
        errors: RefCell::default(),
        version,
        source,
        scopes: vec![Scope::new(Kind::Module, &module.body, None)],
        in_try: false,
    };
    check.visit_body(&module.body);
    let mut errors = check.errors.into_inner();
    errors.sort_by_key(|e| e.range.start());
    match errors.first() {
        Some(error) => ("checker-refuses", error.to_string()),
        None => ("passes", String::new()),
    }
}

#[allow(dead_code)]
fn _ranged(_: &dyn Ranged) {}
```

</details>

Assisted-by: Claude:claude-opus-5-5
