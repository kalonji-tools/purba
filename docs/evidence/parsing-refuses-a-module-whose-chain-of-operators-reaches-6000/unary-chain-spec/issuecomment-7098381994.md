> Partly corrected by [spec correction 1](https://github.com/kalonji-tools/purba/issues/1192#issuecomment-7100119968): a second `*` gets `invalid syntax` only in a target, the 17 modules, the stack of a release build, the source of the limit on WASI, the prototype, and two details of the change.

> Partly corrected by [spec correction 2](https://github.com/kalonji-tools/purba/issues/1192#issuecomment-7101208937): a target that is the chain itself gets ruff's error short of 6,000, the line does not repeat CPython's error for a chain that CPython refuses as a syntax error, the commands of the tables, and `run_with`.

> Partly corrected by [spec correction 3](https://github.com/kalonji-tools/purba/issues/1192#issuecomment-7101923248): the range runs to 5,970, the rows that set_expr_ctx does not follow, the backslash, the prototype, and the joined row of the tests.

## Spec, read against `main` at `781867ec`

`main` moved from `f546586b` to `781867ec` since the issue was filed. Each fact of the issue still holds on a wheel built from `781867ec`.

The person agreed on 2026-11-23, before this spec:

- **Parsing refuses a module whose chain of operators reaches 6,000, before ruff parses it.** CPython's parser refuses the same module, so no module that CPython loads is refused.
- **The line names CPython's error: `MemoryError: Parser stack overflowed - Python source too complex to parse`.** CPython prints the same line for a chain from 5,955 to 5,999, at the load.
- **One pull request answers this issue, and [#1195](https://github.com/kalonji-tools/purba/issues/1195) and [#1198](https://github.com/kalonji-tools/purba/issues/1198) ride along.** One count reaches the subscripted value of #1195 and the starred target of #1198.

### Today and after

```
 purba test_deep.py        (def test_deep(): / -×200,000 x = 1 / assert 1 == 1)
   parse ─┬─ today: ruff parses the target, then marks it "store" with
          │         set_expr_ctx, which does not grow the stack → SIGSEGV, exit 139
          └─ after: the lexer pass of the bracket also counts the chain; 6,000 → refused
                    test_deep.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
                    0 cases; 1 project error                                                  exit 4
```

### The probe

Wheel built with `mise run build` from `781867ec`, Linux, CPython 3.12.14. Each module is `def test_deep():`, one line, and `    assert 1 == 1`. CPython is `compile(source, path, "exec")` on 3.12.14, 3.13.13, 3.14.4 and 3.14.10t. The four builds give the same words for every row.

```
 line                               purba on 781867ec                         CPython, four builds
 ─────────────────────────────────  ────────────────────────────────────────  ──────────────────────────────
 -×5,999 x = 1                      SyntaxError: Invalid assignment target    MemoryError: Parser stack …
 -×6,000 x = 1                      SyntaxError: Invalid assignment target    MemoryError: Parser stack …
 -×50,000 x = 1                     SyntaxError: Invalid assignment target    MemoryError: Parser stack …
 -×100,000 x = 1                    nothing, exit 139                         MemoryError: Parser stack …
 not ×200,000 x = 1                 nothing, exit 139                         MemoryError: Parser stack …
 y = (-×200,000 x)[0]       #1195   nothing, exit 139                         MemoryError: Parser stack …
 200 × -×5,999, joined by 199 (     nothing, exit 139                         MemoryError: Parser stack …
 ( -⏎ ×200,000 x) = 1               nothing, exit 139                         MemoryError: Parser stack …
 * ×20,000 x = 1            #1198   SyntaxError: Starred expression cannot …  SyntaxError: invalid syntax 2:7
 * ×50,000 x = 1            #1198   nothing, exit 139                         SyntaxError: invalid syntax 2:7
 *- ×100,000 x = 1          #1198   nothing, exit 139                         SyntaxError: invalid syntax 2:7
 y = lambda: ×200,000 x             MemoryError: Parser stack …, at load      MemoryError: Parser stack …
 y = x if y else ×200,000 x         MemoryError: Parser stack …, at load      MemoryError: Parser stack …
 y = a ** - ×200,000 x              MemoryError: Parser stack …, at load      MemoryError: Parser stack …
```

Only a chain that `set_expr_ctx` follows crashes: a unary operand, a starred value, a tuple and a list ([`parser/helpers.rs` L10-L31 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/helpers.rs#L10-L31)). That `set_expr_ctx` is the frame that overflows is a reading of the code, and unmeasured.

CPython's limit is `MAXSTACK`, 6,000 levels of its parser ([`parser.c` L13 at `v3.12.0`](https://github.com/python/cpython/blob/v3.12.0/Parser/parser.c#L13), [L17 at `v3.13.0`](https://github.com/python/cpython/blob/v3.13.0/Parser/parser.c#L17), [L17 at `v3.14.4`](https://github.com/python/cpython/blob/v3.14.4/Parser/parser.c#L17)). Each unary operator is one call of `factor_rule` or `inversion_rule`, and each call is one level ([`factor_rule`](https://github.com/python/cpython/blob/v3.12.0/Parser/parser.c#L13799) and [`inversion_rule`](https://github.com/python/cpython/blob/v3.12.0/Parser/parser.c#L11971) at `v3.12.0`). The smallest chain that the four builds refuse:

```
 line                      -     +     ~     not   - (spaced)
 ────────────────────────  ────  ────  ────  ────  ──────────
 OPx = 1, top level        5,964 on 3.12.14; 5,963 on the other three, each operator
 y = OPx, top level        5,968 on all four, each operator
 OPx = 1, in a def         5,957 on 3.12.14; 5,955 on the other three, each operator
 y = (OPx)[0], top level   5,958 on all four, each operator
```

The count below gives 6,000 for each of these 17 modules, and the four builds refuse each of them: `-`, `not`+`-`, `+-~` mixed, a binary `a -` before the chain, 6 chains of 1,000 joined by 5 brackets (`(`, `[`, `{`), 200 `-(` and then 5,800, a chain split by a line break, by a comment or by a backslash inside brackets, an f-string field, a subscripted value, a lambda body, `[*` and 5,999 `-`, and `a *` and 5,999 `-`.

### The change

In `crates/parsing/src/lib.rs`, `too_deep` lexes once, as today, and counts a chain beside the brackets:

- `-`, `+`, `~`, `not` and `*` each add 1 to the chain.
- An open bracket keeps the chain before it, and a new chain starts inside. The count is the sum of the chains kept and the chain inside.
- A closing bracket drops the chain inside and the chain kept before it.
- A comment or a line break inside brackets does nothing. Any other token ends the chain.
- At a count of 6,000, `too_deep` gives the operator that reached it.

`parse_source` returns whichever error comes first in the tokens: the bracket opened inside 200 others, or the operator. For the operator it returns a new `Error::Overflow`, whose display is `MemoryError: Parser stack overflowed - Python source too complex to parse`, and which holds the place of that operator. `crates/command/src/lib.rs` reports it as a project error, as it reports `Error::Syntax`.

A prototype of the count, with the words in `Error::Syntax`, on `781867ec`: each row above that exits 139 exits 4 with the words. `-`×5,999 `x = 1` still gives `Invalid assignment target`.

The records:

- A new record, drafted for the person: parsing refuses a module whose chain of operators reaches 6,000.
- [Parsing refuses a module that opens a bracket inside 200 others](https://github.com/kalonji-tools/purba/blob/781867ec/docs/decisions/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others.md) is rewritten where it says that parsing does not refuse a chain, and its links to #1192 and #1195 go.
- [purba parses Python with ruff's parser](https://github.com/kalonji-tools/purba/blob/781867ec/docs/decisions/purba-parses-python-with-ruff.md?plain=1#L25) L25 links a probe of `test_deep_broken.py` with a row of `-`. That row is now refused before ruff parses it, so the row changes, and L25 links a new probe. On the prototype, a module of `a ** -`×20,000 and then `def test_one(:` aborts on a 256 KiB stack without `stacker`, and gives ruff's error with it. L61 links the new record beside the bracket.

### Tests

```
 test                                                                  fails today because
 ────────────────────────────────────────────────────────────────────  ─────────────────────────────────────
 parse.rs  a_chain_of_6000_operators_refuses_the_module                ruff parses each 6,000 row, no error
   rows - + ~ not * and mixed; 5,999 parses, 6,000 refused, words + place
 parse.rs  a_chain_through_brackets_counts_each_part                   ruff parses the 6,000 rows
   6 chains of 1,000 joined by 5 ( refused; (-×5,000 a, -×5,000 b) parses
 parse.rs  a_chain_split_by_a_comment_or_a_line_break_counts           ruff parses each row
 parse.rs  a_target_or_a_subscripted_value_that_chains_deep_is_        the parse overflows its 256 KiB stack
   refused  -×200,000, not×200,000, *×50,000, (-×200,000 x)[0],
   200 × -×5,999 joined by 199 (, on a thread
 skeleton.bats  "a target that chains too deep prints CPython's       purba prints nothing and exits 139
   words once, and no test of it"  after L535
```

One test changes its expected value. On `main`, `a_module_whose_parser_stack_cpython_overflows_first_is_refused_for_its_brackets` (parse.rs L872) expects the bracket at 2:201. Its first line chains 50,000 `-`, so it now gets the overflow at 1:6004 (the prototype gives that place), and its name changes.

Seven rows use 20,000 or 200,000 `-` to show that a walk, a drop or a load survives deep nesting. Each now meets the refusal. Each becomes `a ** -` repeated as often, which ruff nests as deep, which ends each chain after one `-`, and which CPython refuses at the load with the same `MemoryError`. The walk test's count of expressions changes with it.

```
 crates/parsing/tests/parse.rs       L704   a_module_that_nests_deeper_than_its_stack_frees_its_tree
 crates/parsing/tests/parse.rs       L730   a_module_that_nests_deeper_than_its_stack_and_does_not_parse_frees_its_tree
 crates/parsing/tests/walk.rs        L296   a_walk_over_nodes_that_nest_deeper_than_the_stack_returns
 crates/assertion/tests/rewrite.rs   L613   a_module_that_nests_deeper_than_the_stack_is_rewritten
 crates/assertion/tests/load.rs      L529   a_module_that_nests_too_deep_is_cpythons_error_at_the_load
 crates/selection/tests/select.rs    L662   a_body_that_nests_deeper_than_the_stack_does_not_crash_selection
 crates/selection/tests/select.rs    L1356  an_expectation_that_nests_deeper_than_the_stack_does_not_crash_selection
```

On the prototype, the six rows of these tests that run `-` through the parse fail with the refusal, and the row of `parse.rs` L730 passes, because it asks only for some syntax error.

### Disclosures

- A chain of 5,955 to 5,999 still reaches CPython's load. It gives CPython's line, as today, and a blocked test.
- A module that this count refuses gives no blocked test. Parsing refuses it before CPython's load can block a test.
- The count starts a chain at a binary `-`, `+` or `*` too, so `a - -x` counts 2. The row with `a -` before 5,999 `-` shows that CPython still refuses at 6,000.
- `*` is not a unary operator. CPython refuses a second `*` in a row with `invalid syntax`, so a chain that holds two refuses no module that CPython loads. `**` ends a chain.
- The line carries no place, as CPython's `MemoryError` carries none. The error holds the place of the operator for the tests.
- On a 256 KiB thread, a debug build overflows on a target of 5,999 `-`. It needs between 512 KiB and 1 MiB, and a release build needs at most 512 KiB. The wheel parses a target of 50,000 `-` without an overflow, so the limit leaves at least 8 times that depth. Which thread `Rewrite::of_source` parses on is unmeasured.
- Counting adds work to each token of the lexer pass. Its cost is unmeasured.
- No test shows a walk over 20,000 unary operators in a row. The rows of `a ** -` hold 20,000 unary operators, each under a power.
- CPython on WASI sets `MAXSTACK` to 4,000, and 3.13 and 3.14 set it to 1,000 in a debug build there. It refuses more modules, so this count still refuses no module that it loads.
- The line repeats CPython's error, and the form of the line does not change, so no blind rating runs.
- 3.14.10t is the free-threaded build that uv installs here. Earlier probes used 3.14.7t.

Assisted-by: Claude:claude-opus-5-5




