> Partly corrected by [spec correction 1](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7087890613): the rows of nested f-string format specs are refused too, so they leave the four tests that have one, one line of the disclosures below is false, and one is incomplete.

> Partly corrected by [spec correction 2](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7088528344): the lexer gives the range of a token, the decision moves into a record of its own, a target of 200,000 unary operators still crashes, the date of the agreement is 2026-11-22 in UTC, and four citations below were loose.

> Partly corrected by [spec correction 3](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7095458787): the prototype gives no start where CPython gives a `MemoryError`, the disclosure of the search over prefixes is false from `ae854267`, and the pointer above held a wrong count.

> Partly corrected by [spec correction 4](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7095967261): each "3.14.7" below is the free-threaded build 3.14.7t, two lines below are scoped or linked, and the diagram's cause is a reading of the code.

> Partly corrected by [spec correction 5](https://github.com/kalonji-tools/purba/issues/1163#issuecomment-7096543745): a t-string that nests 200 brackets is refused in the words of the bracket on CPython 3.12 and 3.13, which say invalid syntax.

## Spec, read against `main` at `f546586b`

`main` moved from `0029170f` to `f546586b` since the issue was filed. Those commits changed `crates/parsing/src/lib.rs`, but not `parse_source`. Each fact of the issue still holds on a wheel built from `f546586b`.

The person agreed on 2026-11-23, before this spec:

- **Parsing refuses a module that opens a bracket inside 200 others, before ruff parses it.** CPython's tokenizer refuses the same module with `too many nested parentheses`, so no module that CPython loads is refused.

### Today and after

```
 purba test_deep_50000.py
   parse ─┬─ today: ruff parses the target, then marks it "store"
          │         with a recursion that does not grow the stack → SIGSEGV, exit 139
          └─ after: ruff's lexer counts the brackets; 201 deep → refused
                    test_deep_50000.py project error: SyntaxError: too many nested parentheses
                    0 cases; 1 project error                                   exit 4
```

### The probe

Wheel built with `mise run build` from `f546586b`, Linux. Each module is `def test_deep():`, one line of the shape, and `assert 1 == 1`. CPython is `compile(source, path, "exec")`.

```
 shape, 50,000 deep          purba on f546586b                         CPython 3.12.14 and 3.14.7
 ──────────────────────────  ────────────────────────────────────────  ──────────────────────────────────────────
 (((x,),)…) = 1              nothing, exit 139                         SyntaxError: too many nested parentheses
 [[[x]]…] = 1                nothing, exit 139                         SyntaxError: too many nested parentheses
 for (((x,),)…) in []        nothing, exit 139                         SyntaxError: too many nested parentheses
 ---…x = 1                   SyntaxError: Invalid assignment target    MemoryError: Parser stack overflowed - …
 not not …x = 1              SyntaxError: Invalid assignment target    MemoryError: Parser stack overflowed - …
 y = (((x,),)…)[0]           CPython's words, a blocked case           SyntaxError: too many nested parentheses
```

Only a target that nests through brackets crashes. [`set_expr_ctx`](https://docs.rs/crate/ruff_python_parser/0.0.23/source/src/parser/helpers.rs) recurses through a tuple, a list, a starred value and a unary operand. A target of 50,000 unary operators does not crash. Why it does not is unmeasured.

CPython's limit, measured on 3.12.14 and 3.14.7, and read from the source of [3.12.0](https://github.com/python/cpython/blob/v3.12.0/Parser/tokenizer.h#L14), [3.13.0](https://github.com/python/cpython/blob/v3.13.0/Parser/lexer/state.h#L7) and [3.14.4](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/state.h#L7) ([the check](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/lexer.c#L1305-L1306)):

```
 brackets           ( [ {      f"{ + ( …
 200 deep           compiles   compiles  (the f-string's { counts: f"{" + 199 "(")
 201 deep           refused    refused
```

A prototype of the change below, on `f546586b`, gives the start that CPython gives in each row. CPython's column counts characters, as purba's does.

```
 module                                         purba after    CPython 3.12.14 and 3.14.7
 ─────────────────────────────────────────────  ─────────────  ────────────────────────────────────────
 x = 1 / y = ( ×201 1 ) ×201                    2:205          2:205
 (((x,),)…) = 1, 201 deep                       1:201          1:201
 the module of the issue, 50,000 deep           2:205          2:205
 f"{ ×1 then ( ×200                             1:207          1:207
 s = 'é'; y = [ ×201                            1:214          1:214
 def f(: / pass / y = ( ×201                    3:204          3:204   (CPython names the nesting first)
 y = - ×50,000 1 / (((x,),)…) = 1, 50,000 deep  2:201          MemoryError: Parser stack overflowed
 s = "( ×300"  # [ ×300                         parses         compiles
 200 deep target                                parses         compiles
```

On that prototype's wheel, the three modules that crashed exit 4 with `project error: SyntaxError: too many nested parentheses`.

### The change

In `crates/parsing/src/lib.rs`, `parse_source`, before ruff parses:

- `opens_past_the_limit(source)` lexes with ruff's lexer and counts `Lpar`, `Lsqb` and `Lbrace` up and their closers down. It is `true` at a bracket opened inside 200 others.
- `too_deep(source)` gives that bracket's offset. ruff's lexer gives no offset, so it finds the shortest prefix that opens past the limit. The bracket ends that prefix.
- `parse_source` returns `Error::Syntax` with `too many nested parentheses`, from the bracket to the character after it.
- `place(lines, source, offset)` holds the body of `Module::position`, so that the error has a place before a `Module` exists.

`purba-parses-python-with-ruff.md` L54-L57 says the feature `stacker` keeps a deep module from overflowing. The pull request drafts that paragraph again for the person, with two rows in its Context: `set_expr_ctx` recurses with no growth, and CPython refuses a bracket opened inside 200 others.

### Tests

```
 test                                                              fails today because
 ────────────────────────────────────────────────────────────────  ───────────────────────────────────────────
 parse.rs  a_bracket_opened_inside_200_others_refuses_the_module   ruff parses each 201 row with no error
   rows ( [ { and f"{, 200 parses, 201 refused, words + place
 parse.rs  an_assignment_target_that_nests_deeper_than_its_        the parse overflows its 256 KiB stack
   stack_is_refused  tuple, list, for, 50,000, on a thread
 parse.rs  a_module_whose_parser_stack_cpython_overflows_first_    the parse overflows its stack
   is_refused_for_its_brackets  the last row with MemoryError
 parse.rs  a_bracket_in_a_string_or_a_comment_is_not_counted       passes today; kills a count of bytes
 skeleton.bats  "a module that nests too deep prints CPython's     purba prints nothing and exits 139
   words once, and no test of it"  beside L505
```

Five tests nest 3,000 or 20,000 brackets to show a walk does not overflow. Each now meets the refusal, so its brackets go. Each keeps its `-` rows, and the four that have a row of f-string format specs keep it. Both still parse.

```
 crates/parsing/tests/parse.rs       L700  a_module_that_nests_deeper_than_its_stack_frees_its_tree      row L706-L713
 crates/parsing/tests/walk.rs        L283  a_walk_over_nodes_that_nest_deeper_than_the_stack_returns     row L299-L308
 crates/assertion/tests/rewrite.rs   L601  a_module_that_nests_deeper_than_the_stack_is_rewritten        row L614-L621
 crates/selection/tests/select.rs    L659  a_body_that_nests_deeper_than_the_stack_does_not_crash_…      row L663-L670
 crates/selection/tests/select.rs    L1362 an_expectation_that_nests_deeper_than_the_stack_does_not_…    L1365, L1368
```

### Disclosures

- A module that CPython refuses first for another reason gets the words of the nesting. The probe shows one: CPython's parser stack overflows before its tokenizer reaches the brackets.
- The error ends after the bracket, as ruff's errors do. CPython's `end_offset` equals its `offset`.
- A module that nested brackets deeper than 200 and reached the load gave CPython's words and a blocked case. It now gives a project error and no case, as the last row of the first table shows.
- `ruff_python_parser::lexer::lex` is public but `#[doc(hidden)]`. The pin `=0.0.23` holds it.
- Each parse lexes the module once more before ruff parses it. A refused module is lexed again for each step of the search for the prefix. The cost of either is unmeasured.
- A pattern or an expectation can no longer nest deeper than 200 brackets, so no test shows that a walk survives one. The rows of `-` still nest 20,000 deep.
- ruff's lexer, run alone, does not count past 200 the `{` of 3,000 nested format specs, and those rows still parse. Why is unmeasured.
- CPython 3.13's limit is read from its source. 3.13 and 3.14t are not run.




