# Parsing matches the shape of each expectation in Rust, on ruff's AST

## Context and Problem Statement

Selection and assertion both read the shape of an [expectation](../../CONTEXT.md#expectation).
Parsing matches that shape for both.
[purba parses Python with ruff's parser](purba-parses-python-with-ruff.md#decision-outcome) chose the parser.

| fact | source |
|---|---|
| parsing holds what selection and assertion share: the asserts at the end of a test, the blocks of a statement, and each assert's shape | [the landscape, L59](https://github.com/kalonji-tools/purba/blob/7b0139f2/LANDSCAPE.md?plain=1#L59) |
| no part but parsing turns Python source into an AST | [the landscape, L146](https://github.com/kalonji-tools/purba/blob/7b0139f2/LANDSCAPE.md?plain=1#L146) |
| a prototype wrote each shape as an ast-grep rule, a tree pattern on tree-sitter's tree | [issuecomment-7046130155.md L5, L9](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/issuecomment-7046130155.md) |
| on the 79 modules under `tests/`, the rules and purba give the same 14 findings | [issuecomment-7046130155.md L7](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/issuecomment-7046130155.md) |
| on 21 test modules that the prototype wrote, the rules and purba disagree on 7 | [issuecomment-7046130155.md L11](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/issuecomment-7046130155.md) |
| tree-sitter gives `def test_sum(:` a tree with no error node, and ruff refuses it | [issuecomment-7046130155.md L13, L15](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/issuecomment-7046130155.md), which names no version of ast-grep |
| the rules find a breach in a comment in a list or a comparison, a `\` in a comparison, or the `( )` around a generator, and purba passes each of them | [issuecomment-7046130155.md L13, L16-L19](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/issuecomment-7046130155.md), which names no version of ast-grep |
| the rules restate which `def` is a test, and disagree with selection on 2 test modules | [issuecomment-7046130155.md L1, L13, L20-L21, L26](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/issuecomment-7046130155.md) |

## Considered Options

- **Tree patterns, as ast-grep rules on tree-sitter's tree.** ast-grep reads each module through a second tree, tree-sitter's. Its rules and purba disagree where the two trees differ.

## Decision Outcome

**Reach:** `crates/parsing/**` `crates/selection/**` `crates/assertion/**`

**Area:** parsing

**Parsing matches the shape of each expectation in Rust, on ruff's AST.**
The shape and the test that selection names come from one tree, the tree that ruff gives.

- **Selection and assertion read the shape of each expectation that parsing gives.** Neither part matches the shape of an expectation on its own.

**Downside:**

- **A reader of a shape reads Rust.** A tree pattern reads more like the Python it matches than Rust does. That is a judgement.

## Confirmation

`.cargo/clippy.toml` refuses a call of ruff's parser outside parsing.
The reviewer reads each tool that a change adds for a second parser.
`crates/parsing/tests/parse.rs` checks the shapes, the asserts at the end of a test, and the blocks of a statement.
`mise run test:rust` runs it.

[How do the shapes of an expectation look as tree patterns?](https://github.com/kalonji-tools/purba/issues/1128) holds the measurement, in [issuecomment-7046130155.md L5-L21](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/issuecomment-7046130155.md).

## Evidence

- **[tree-pattern-prototype](../evidence/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast/tree-pattern-prototype/).** The agent's resolution of [How do the shapes of an expectation look as tree patterns?](https://github.com/kalonji-tools/purba/issues/1128), as it read on 2026-11-20. Its prototype writes each shape as an ast-grep rule. It compares the findings of the rules and of purba on the 79 modules under `tests/` and on 21 probe modules.
