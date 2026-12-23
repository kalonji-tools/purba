# Parsing hands on no tree that ruff recovered

## Context and Problem Statement

ruff's parser recovers from a syntax error, and gives one tree beside the errors it finds.
Parsing kept only whether ruff found an error, and handed the recovered tree to selection and assertion.
[purba parses Python with ruff's parser](purba-parses-python-with-ruff.md#decision-outcome) chose the parser, and says that a syntax error is a project error.

| fact | source |
|---|---|
| selection names `test_bad1` from the tree that ruff recovered for `def test_bad1(:`, and each test of the module prints as blocked | [issuecomment-6498427165.md L8, L10-L15, L28](../evidence/parsing-hands-on-no-tree-that-ruff-recovered/recovered-tree-task/issuecomment-6498427165.md) |
| a module with a syntax error and no test prints `0 tests`, and exits 2 | [issuecomment-6491871031.md L5, L11-L12](../evidence/parsing-hands-on-no-tree-that-ruff-recovered/recovered-tree-task/issuecomment-6491871031.md) |
| ruff passes `return` outside a function, and `nonlocal` with no binding, and CPython refuses both | [issuecomment-6491871031.md L1, L5, L9-L10, L15](../evidence/parsing-hands-on-no-tree-that-ruff-recovered/recovered-tree-task/issuecomment-6491871031.md) |
| ruff lists three errors for a module where CPython names one, and two of them come from one mistake | [issuecomment-6498427165.md L50, L55, L118, L120](../evidence/parsing-hands-on-no-tree-that-ruff-recovered/recovered-tree-task/issuecomment-6498427165.md) |
| ruff's own drop of a recovered tree overflows a 256 KiB stack on a module that nests deep | [issuecomment-6498427165.md L59, L83](../evidence/parsing-hands-on-no-tree-that-ruff-recovered/recovered-tree-task/issuecomment-6498427165.md) |

## Considered Options

- **`Module` keeps `has_syntax_error()`, and each part that reads the tree checks it.** A part that omits the check reads a recovered tree, as selection did when it named `test_bad1`.

## Decision Outcome

**Reach:** `crates/parsing/**` `crates/command/**` `crates/assertion/**` `tests/**` `/Cargo.toml`

**Area:** parsing

**Parsing hands on no tree that ruff recovered.**

- **A module with a syntax error gives a [project error](../../CONTEXT.md#project-error) in place of a module.** Command prints the module's line, and hands nothing to selection, assertion or execution.
- **The error holds ruff's first syntax error: its message, and the line and column where it starts and ends.** A column counts Unicode scalars, in the text after a byte order mark.
- **Its text is `SyntaxError: ` and ruff's message, and holds no location.** The line reads `<path> project error: SyntaxError: <message>`.
- **A module that opens a bracket inside 200 others gets the error of that bracket in place of ruff's.** [Parsing refuses a module that opens a bracket inside 200 others](parsing-refuses-a-module-that-opens-a-bracket-inside-200-others.md#decision-outcome) holds it.
- **A module whose chain of operators reaches 6,000 gets the error of that chain in place of ruff's.** [Parsing refuses a module whose chain of operators reaches 6,000](parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md#decision-outcome) holds it.

```
test_paren.py project error: SyntaxError: Expected a parameter or the end of the parameter list
0 cases; 1 project error
```

**Downside:**

- **The printed line names no line or column.** CPython's text names the line. Reporting renders the location in its design in depth.
- **ruff's words and lines are not CPython's.** For `x = (` on the last line, ruff names the line after it.
- **Two parts find syntax errors, and print two texts.** A syntax error that ruff passes, such as `return` outside a function, shows at load in CPython's words. [CPython alone refuses the syntax that its version lacks](cpython-alone-refuses-the-syntax-that-its-version-lacks.md#decision-outcome) keeps the syntax of a version at load too. [CPython alone refuses a module that its compiler refuses](cpython-alone-refuses-a-module-that-its-compiler-refuses.md#decision-outcome) keeps the checks after a parse there.
- **A second mistake in a module shows only after the first is fixed.** It is an exception to [an error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome), where a part names every error that it finds.
- **The count names no test of a module that does not parse.** It reads `0 cases`, though the file holds tests.

## Confirmation

`mise run test:rust` checks the error, its location, and that the parse of a deep module that does not parse frees its tree.
It checks command's lines for a module that does not parse, with a test and with none.
`mise run test:wheel` checks the lines of a module that does not parse and holds tests, on the installed `purba`.

## Evidence

- **[recovered-tree-task](../evidence/parsing-hands-on-no-tree-that-ruff-recovered/recovered-tree-task/).** The agent's measurement and its spec on [A file that does not parse shows when assertion loads it, and not when parsing reads it](https://github.com/kalonji-tools/purba/issues/671), as they read on 2026-10-29. The measurement runs six modules on the wheel of `main` at `b82e8b6`. It also records what the person decided. The spec builds on `main` at `b64bb14`, and shows what three modules print before and after the change.
