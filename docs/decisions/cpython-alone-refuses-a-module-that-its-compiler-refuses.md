# CPython alone refuses a module that its compiler refuses

## Context and Problem Statement

CPython parses a module, then builds its symbol table and compiles it.
Both later steps can refuse a module that parses.
ruff checks many of their rules in `SemanticSyntaxChecker`, outside its parser.
Parsing runs only ruff's parser.
[Parsing hands on no tree that ruff recovered](parsing-hands-on-no-tree-that-ruff-recovered.md#decision-outcome) decides what parsing does with the errors that ruff's parser reports.

| fact | source |
|---|---|
| parsing calls `parse_unchecked_source(&source, PySourceType::Python)`, and keeps the first entry of `errors()` | [`crates/parsing/src/lib.rs` L427-L431](https://github.com/kalonji-tools/purba/blob/54c3457e/crates/parsing/src/lib.rs#L427-L431) |
| ruff's parser passes a module for each of 64 messages of CPython's compiler and symbol table, such as `'return' outside function` | [parsing-ruff-and-cpython.md L338-L383 at 25249e34](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/ruff-cpython-disagreements/parsing-ruff-and-cpython.md) |
| `SemanticSyntaxChecker` asks its caller about scopes through `SemanticSyntaxContext`, and ruff's own test context answers 10 of its methods with a constant | [ruff's `SemanticSyntaxContext`](https://github.com/astral-sh/ruff/blob/5b27c1ccfaa230fb195855f5cf3404a21e3379cd/crates/ruff_python_parser/src/semantic_errors.rs#L2540-L2651), [ruff's test context](https://github.com/astral-sh/ruff/blob/5b27c1ccfaa230fb195855f5cf3404a21e3379cd/crates/ruff_python_parser/tests/fixtures.rs#L617-L719) |
| of 60 modules that ruff parses, CPython 3.14 refuses 58, and the checker, with a model of scopes, refuses 47 of them | [issuecomment-7063614288.md L5, L8, L10, L26, L42-L45](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/other-judges-probe/issuecomment-7063614288.md) |
| the checker refuses `from .__future__ import braces`, which CPython 3.13 and later run | [issuecomment-7063614288.md L117-L120, L290](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/other-judges-probe/issuecomment-7063614288.md) |
| a module that parsing refuses prints its project error and `0 cases`, and names none of its tests | [parsing hands on no tree that ruff recovered](parsing-hands-on-no-tree-that-ruff-recovered.md#decision-outcome), [issuecomment-7063300104.md L54-L59](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/compiler-refusal-control/issuecomment-7063300104.md) |
| on `e61ce6c4`, a module of `return 1` and a test prints `SyntaxError: 'return' outside function (test_return.py, line 1)` as a project error, and its test as blocked, on each supported CPython | [4_wheel ubuntu-latest py3.12.txt L704 in run 44907738302, job 136856858523](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/refused-module-with-a-test/4_wheel%20ubuntu-latest%20py3.12.txt#L704), [3_wheel ubuntu-latest py3.13.txt L701 in run 44907738302, job 136856858524](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/refused-module-with-a-test/3_wheel%20ubuntu-latest%20py3.13.txt#L701), [7_wheel ubuntu-latest py3.14.txt L701 in run 44907738302, job 136856858506](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/refused-module-with-a-test/7_wheel%20ubuntu-latest%20py3.14.txt#L701), [2_wheel ubuntu-latest py3.14t.txt L727 in run 44907738302, job 136856858581](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/refused-module-with-a-test/2_wheel%20ubuntu-latest%20py3.14t.txt#L727) |
| on `a9450782`, a module of `return 1` alone prints `0 cases`, and the run exits 2 | [2_wheel ubuntu-latest py3.12.txt L706 in run 44908950510, job 136860476321](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/refused-module-alone/2_wheel%20ubuntu-latest%20py3.12.txt#L706) |

## Considered Options

- **Parsing runs `SemanticSyntaxChecker`, and refuses each module that it reports.** Two parts then judge the same rules. The checker misses some modules that CPython refuses. It also refuses a module that CPython runs. Parsing then needs a model of scopes. The count then holds none of the module's tests.
- **Parsing compiles each module with CPython's `compile()`, and refuses what CPython refuses.** Parsing then needs Python for each module. The count then holds none of the module's tests.

## Decision Outcome

**Reach:** `crates/parsing/**` `/Cargo.toml` `tests/skeleton.bats`

**Area:** parsing

**CPython alone refuses a module that its compiler refuses.**
CPython is the one judge of the rules that its compiler applies.
Parsing runs no `SemanticSyntaxChecker`, and no `compile()`.

- **Such a module fails when CPython loads it.** It is a project error in CPython's words, with its file and line. Each test that selection names is blocked.
- **Parsing itself refuses a module that opens a bracket inside 200 others.** [Parsing refuses a module that opens a bracket inside 200 others](parsing-refuses-a-module-that-opens-a-bracket-inside-200-others.md#decision-outcome) holds why.
- **Parsing itself refuses a module whose chain of operators reaches 6,000.** [Parsing refuses a module whose chain of operators reaches 6,000](parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md#decision-outcome) holds why.

**Downside:**

- **Selection and assertion read a module that the CPython of the run cannot compile.** The failed load then wastes that work.
- **A module in which selection names no test shows no error.** A module of `return 1` alone prints only the count.

## Confirmation

`mise run test:rust` checks that each module that the research's table writes out parses. The table is [parsing-ruff-and-cpython.md L342-L357 at 25249e34](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/ruff-cpython-disagreements/parsing-ruff-and-cpython.md).
The `wheel` job of `ci.yml` runs `mise run test:wheel` on Linux, on each Python version, and the `wheel` job of `daily.yml` runs it on macOS.
It checks that a module that opens with `return 1` prints a project error in CPython's words.
It also checks that the module's test prints as blocked.
It checks too that a module of `return 1` alone prints only the count.

## Evidence

- **[ruff-cpython-disagreements](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/ruff-cpython-disagreements/).** A study of where ruff's parser, as purba calls it, and CPython disagree on whether a module parses. It fed ruff and four CPython builds a hand corpus, a differential fuzz, and every Unicode code point.
- **[refused-module-with-a-test](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/refused-module-with-a-test/).** The logs of the 6 `wheel` jobs of `CI` run 44907738302, on `e61ce6c4`. Four jobs ran on Ubuntu, one for each supported CPython. Two jobs ran on macOS, and each ran two of the four CPythons. Each bats suite passed, with the test `a module CPython's compiler refuses prints CPython's error once, and its test as blocked`.
- **[refused-module-alone](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/refused-module-alone/).** The log of the `wheel ubuntu-latest py3.12` job of `CI` run 44908950510, on `a9450782`. Its bats suite passed, with the test `a module CPython's compiler refuses, with no test, prints only its count`.
- **[other-judges-probe](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/other-judges-probe/).** The agent's probe on [Which part speaks for a syntax error that ruff passes and CPython refuses?](https://github.com/kalonji-tools/purba/issues/1131), as it read on 2026-11-21. It runs ruff's `SemanticSyntaxChecker`, with its own model of scopes, and the `compile()` of four CPythons on 60 modules that ruff parses. On 3.14, the checker refuses 47 modules that CPython refuses, passes 11 more, and refuses one that CPython runs.
- **[compiler-refusal-control](../evidence/cpython-alone-refuses-a-module-that-its-compiler-refuses/compiler-refusal-control/).** The agent's control on the pull request [test: pin that CPython alone refuses what its compiler refuses](https://github.com/kalonji-tools/purba/pull/1142), as it read on 2026-11-21. On a clone at `a9450782`, it makes parsing refuse the first error that ruff's `SemanticSyntaxChecker` reports. All three tests then fail, and the bats output shows ruff's words and `0 cases`, with no line for the test.
