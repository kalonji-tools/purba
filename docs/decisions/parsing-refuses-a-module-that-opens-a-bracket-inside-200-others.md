# Parsing refuses a module that opens a bracket inside 200 others

## Context and Problem Statement

ruff's parser grows the stack while it parses a module that nests deep.
It does not grow the stack while it marks an assignment target, or a value before a subscript.
A target that nests deep makes purba die with no line.
Only the code, and no probe, names `set_expr_ctx` as the frame that overflows.

| fact | source |
|---|---|
| with the feature `stacker`, ruff's parser grows the stack through `stacker::maybe_grow` | [`parser/mod.rs` L950-L961 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/mod.rs#L950-L961) |
| ruff marks the context of an assignment target with `set_expr_ctx`, which calls itself for each tuple, list, starred value and unary operand, and does not grow the stack | [`parser/helpers.rs` L10-L31 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/helpers.rs#L10-L31) |
| before a subscript, ruff marks the value with `set_expr_ctx` | [`parser/expression.rs` L889-L891 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/expression.rs#L889-L891) |
| at `0.0.23` with `stacker`, purba prints nothing and exits 139 on a module whose assignment target nests 50,000 tuples deep | [issuecomment-7087813195.md L32, L35, L37](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/issuecomment-7087813195.md), [`Cargo.toml` L20 at `f546586b`](https://github.com/kalonji-tools/purba/blob/f546586b/Cargo.toml#L20) |
| on `f546586b`, a module whose brackets nest 50,000 deep in a value reaches the load, and its test is a blocked test | [issuecomment-7087813195.md L32, L35, L42, L110, L114](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/issuecomment-7087813195.md) |
| CPython's tokenizer refuses a bracket opened inside 200 others with `too many nested parentheses`, and counts `(`, `[`, `{` and the `{` of an f-string | [`tokenizer.h` L14 at `v3.12.0`](https://github.com/python/cpython/blob/v3.12.0/Parser/tokenizer.h#L14), [`state.h` L7 at `v3.13.0`](https://github.com/python/cpython/blob/v3.13.0/Parser/lexer/state.h#L7), [`state.h` L7](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/state.h#L7) and [`lexer.c` L1305-L1306](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/lexer.c#L1305-L1306) at `v3.14.4` |
| CPython 3.12.14, 3.13.13, 3.14.4 and 3.14.7t refuse the bracket 201 deep, start and end that error at the bracket, and compile 200 | [issuecomment-7095967261.md L17, L22-L23](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/issuecomment-7095967261.md) |
| the same four builds name their own error first for a module whose parser stack overflows (`MemoryError: Parser stack overflowed - Python source too complex to parse`), whose format specs nest 4 deep, or whose earlier line holds an error of the tokenizer | [issuecomment-7095967261.md L17, L29-L30, L32-L38](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/issuecomment-7095967261.md) |
| a module of 200,000 `lambda:`, then 201 brackets, gets `too many nested parentheses` from purba, and the `MemoryError` from CPython | [issuecomment-7100987388.md L8, L16, L22](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/stack-overflow-probes/issuecomment-7100987388.md) |
| CPython 3.12.14 and 3.13.13 have no t-string, and refuse `x = t"{` + 200 `(` as `invalid syntax` at 1:6; CPython 3.14.4 and 3.14.7t refuse it as `too many nested parentheses` | [issuecomment-7096543745.md L5, L7, L10-L13](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/issuecomment-7096543745.md) |
| `ruff_python_parser::lexer::lex` and `Lexer::current_range` are public, and ruff hides them from its documentation | [`lexer.rs` L123-L127](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/lexer.rs#L123-L127) and [L1557-L1561](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/lexer.rs#L1557-L1561) at `0.17.6` |
| on a module of 1 MB, the median of ten rounds, each the best of 30 parses, rises from 8.95 ms to 9.36 ms when parsing counts the brackets, and the two ranges overlap | [issuecomment-7096543745.md L33, L36, L49, L52](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/issuecomment-7096543745.md) |

## Considered Options

- **Parsing asks CPython's compiler for the error of a module that nests too deep.** CPython gives a `MemoryError` and no syntax error for a module whose parser stack overflows before the bracket. ruff then parses that module, and can overflow the stack on it.
- **Parsing grows the stack to fit the length of the module, around ruff's parse.** The size of a frame of `set_expr_ctx` is a guess.

## Decision Outcome

**Reach:** `crates/parsing/**` `crates/selection/tests/**` `crates/assertion/tests/**` `tests/skeleton.bats`

**Area:** parsing

**Parsing refuses a module that opens a bracket inside 200 others, before ruff parses it.**
CPython refuses the same module.
So purba refuses no module that CPython loads.
Parsing counts the brackets in the tokens of ruff's lexer.

- **The error is a project error with the words of CPython's tokenizer, `too many nested parentheses`.** It starts at the bracket that opens inside 200 others. Where CPython's tokenizer reads the same tokens, its error starts at that bracket too. A chain of 6,000 operators before the bracket gets the error of [parsing refuses a module whose chain of operators reaches 6,000](parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md#decision-outcome) instead.
- **This is an exception to [CPython alone refuses a module that its compiler refuses](cpython-alone-refuses-a-module-that-its-compiler-refuses.md#decision-outcome).** ruff can overflow the stack on an assignment target that nests deep, before CPython loads the module.
- **This error comes before ruff's first syntax error.** [Parsing hands on no tree that ruff recovered](parsing-hands-on-no-tree-that-ruff-recovered.md#decision-outcome) holds the error that ruff finds.
- **This is an exception to [an error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome).** Parsing names this error alone, and no error of ruff.
- **This is an exception to [CPython alone refuses the syntax that its version lacks](cpython-alone-refuses-the-syntax-that-its-version-lacks.md#decision-outcome).** On CPython 3.12 and 3.13, a t-string that nests 200 brackets gets this error, and not CPython's `invalid syntax` at the load.
- **[purba parses Python with ruff's parser](purba-parses-python-with-ruff.md#decision-outcome) holds the feature `stacker`.** The feature does not grow the stack where ruff marks an assignment target or a value before a subscript. Parsing refuses a module whose mark nests through 200 brackets. [Parsing refuses a module whose chain of operators reaches 6,000](parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md#decision-outcome) holds the refusal of a mark that nests through operators.

**Downside:**

- **A module that CPython refuses first for another reason gets the error of the bracket.** One such module overflows CPython's parser stack through a row that parsing does not count, such as a row of `lambda:`. Another nests its format specs too deep. Another holds an earlier error of the tokenizer. On CPython 3.12 and 3.13, a t-string that nests the brackets is such a module too.
- **The error ends after the bracket.** CPython's error ends where it starts.
- **A module whose brackets nest past 200 gives no blocked test.** Parsing refuses it before CPython's load can block its test.
- **Parsing lexes each module once more before ruff parses it.** The Context measures the cost on a large module.
- **ruff hides `lex` and `Lexer::current_range` from its documentation.** The exact pin of [purba parses Python with ruff's parser](purba-parses-python-with-ruff.md#decision-outcome) holds them.
- **No test shows that a walk survives more than 200 nested brackets.** The tests of each walk nest deep through a row of `a ** -` or `1 ** -`, and through subscripts, instead.

## Confirmation

| what it checks | where |
|---|---|
| 200 and 201 brackets of each kind, and the place of the error | `mise run test:rust`, `crates/parsing/tests/parse.rs` |
| a target that nests deep, on a small stack | `mise run test:rust`, `crates/parsing/tests/parse.rs` |
| a bracket in a string or a comment | `mise run test:rust`, `crates/parsing/tests/parse.rs` |
| `purba` exits 4 with the words of the tokenizer on a target that nests deep | `mise run test:wheel`, `tests/skeleton.bats` |

[An assignment target that nests deep crashes purba with no output](https://github.com/kalonji-tools/purba/issues/1163) holds the measurement, in [issuecomment-7087813195.md L30-L71](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/issuecomment-7087813195.md).

## Evidence

- **[deep-bracket-spec](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/deep-bracket-spec/).** The agent's spec on [An assignment target that nests deep crashes purba with no output](https://github.com/kalonji-tools/purba/issues/1163), and its spec corrections 4 and 5, as they read on 2026-11-23. Five marks at the start of the spec say that spec corrections 1 to 5 partly correct it. A mark at the start of correction 4 says that correction 5 partly corrects it. Correction 5 measures what the count of the brackets costs, in ten rounds on `f704ae72`.
- **[stack-overflow-probes](../evidence/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others/stack-overflow-probes/).** The agent's probe on the pull request [fix: refuse a module whose chain of operators reaches 6,000](https://github.com/kalonji-tools/purba/pull/1199), as it read on 2026-11-23. It gives a wheel of `de5cd02b` and four CPython builds the nine modules that post pass 2 named. One of the modules holds 200,000 `lambda:`, then 201 `(`.
