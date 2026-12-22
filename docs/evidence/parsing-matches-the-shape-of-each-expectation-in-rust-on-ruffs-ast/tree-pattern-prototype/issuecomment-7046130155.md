## Resolved

The prototype is on [`proto/1128-patterns` at `7165b971`](https://github.com/kalonji-tools/purba/tree/7165b971d87209d6ab5c62d6501b294aa7ecc25f/crates/parsing/proto-1128-patterns), which is never merged. It was built from `main` at `94611a47`. Its README has the commands, and it says which rule stands for each Rust function.

**The shapes as tree patterns.** Each shape is an ast-grep util rule: `test-def`, `ending` and `at-the-end`, `check`, `compare`, `read`, `each`, and `literal`. The two strict checks of selection that read a shape are rules: `[not-one-comparison]` and `[computed-expected]`. `blocks` has no rule, because `stopBy: end` walks every block, and it also walks the body of a `def` or a `class`. The rules hold 220 lines that are not a comment or blank. L473-L728 of the Rust holds 200.

**Where the rules and purba agree.** On the 79 modules under `tests/`, 14 findings are in both, and none is in only one.

**The control.** The first run found 22 findings that only the rules gave. The cause: a negative `has` also sees tree-sitter's tokens `[`, `,` and `]`, so no list was a literal. The comparison can see a wrong rule.

**Where they disagree.** On 21 probe modules, 16 findings are in both, 6 are only in the rules, and 1 is only in purba. I predicted all 7 before the run.

| kind | probe | rules | purba |
|---|---|---|---|
| a second parser | `def test_sum(:` | `computed-expected` | `SyntaxError`, 0 cases. tree-sitter recovers the module with no error node. |
| trivia is a node | a comment in a list | `computed-expected` | passed |
| trivia is a node | a comment in a comparison | `not-one-comparison` (3 operands) | passed |
| trivia is a node | a `\` in a comparison | `not-one-comparison` (3 operands) | passed |
| the shape of the grammar | `all((r == 1 for r in rs))` | `not-one-comparison` | passed. tree-sitter keeps the `( )` around the generator, and ruff does not. |
| which `def` is a test | a method of a class | nothing | `computed-expected` |
| which `def` is a test | a name bound twice | `computed-expected` | `name-bound-again` |

**Costs that the prototype shows.**
- A second parser breaks the invariant "one parser", [L146](https://github.com/kalonji-tools/purba/blob/e1490a30/LANDSCAPE.md?plain=1#L146).
- Each shape that tree-sitter keeps and ruff drops needs a fix in a rule.
- The rules must restate how selection finds a test.
- ast-grep is not in `mise.toml`.

The grilling issue [Does parsing keep the shapes of an expectation, as tree patterns or as Rust?](https://github.com/kalonji-tools/purba/issues/1129) decides with this evidence.

Assisted-by: Claude:claude-opus-5-5
