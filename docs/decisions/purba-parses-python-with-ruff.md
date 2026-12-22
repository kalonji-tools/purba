# purba parses Python with ruff's parser

## Context and Problem Statement

purba must parse Python source to find tests.
The parser is load-bearing, because a file that does not parse degrades to "no tests here". That is a wrong answer that looks like a correct one.

The choice was framed as maintained-but-unstable against stable-but-stale.
Neither half survives the sources.

This is also the cheapest moment to decide:

| decide | cost | reversible |
|---|---|---|
| now | one dependency line | yes, both directions |
| after a prescan exists | every statement and expression arm rewrites, 1 to 2 weeks | expensive, asymmetric |
| after a query language ships | AST facts have become a public contract | effectively one-way |

| fact | source |
|---|---|
| `ruff_python_parser` `0.0.18` and `0.0.19` are published from ruff's tags `0.17.1` and `0.17.2` | [issuecomment-7064632646.md L8, L12-L13](../evidence/purba-parses-python-with-ruff/ruff-pin-probes/issuecomment-7064632646.md) |
| at `0.17.1`, `ruff_python_parser` names `stacker` as a plain dependency | [`Cargo.toml` L29 at `0.17.1`](https://github.com/astral-sh/ruff/blob/0.17.1/crates/ruff_python_parser/Cargo.toml#L29) |
| at `0.17.2`, `ruff_python_parser` names `stacker` as an optional dependency, behind a feature `stacker`, and its `[features]` names no `default` | [`Cargo.toml` L29 and L51-L52 at `0.17.2`](https://github.com/astral-sh/ruff/blob/0.17.2/crates/ruff_python_parser/Cargo.toml#L29-L52) |
| with the feature `stacker`, ruff's parser grows the stack through `stacker::maybe_grow` | [`parser/mod.rs` L950-L961 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/parser/mod.rs#L950-L961) |
| at `0.0.23` without `stacker`, the test of `test_deep_broken.py` in `crates/parsing/tests/parse.rs` aborts with a stack overflow, and with `stacker` it passes | [issuecomment-7099433380.md L33-L39, L69-L72](../evidence/purba-parses-python-with-ruff/stack-overflow-probes/issuecomment-7099433380.md) |
| the `.cargo_vcs_info.json` of `0.0.2`, `0.0.12`, `0.0.17` and `0.0.23` names the commit of ruff's tag `0.15.19`, `0.16.6`, `0.17.0` and `0.17.6` | [issuecomment-7066152058.md L9-L18, L21](../evidence/purba-parses-python-with-ruff/ruff-pin-probes/issuecomment-7066152058.md) |
| ruff counts a tab to the next multiple of 2 columns | [`indentation.rs` L38 and L61-L69 at `0.17.6`](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/lexer/indentation.rs#L38-L69) |
| CPython counts a tab to the next multiple of 8 columns | [`state.c` L9](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/state.c#L9) and [`lexer.c` L526](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/lexer.c#L526) at `v3.14.4` |
| at `0.0.23`, parsing refuses the module of the lines `if x:`, ` \t \tpass` and `  \t\tpass` | [issuecomment-7064632646.md L42-L44, L57, L63, L67-L68, L73](../evidence/purba-parses-python-with-ruff/ruff-pin-probes/issuecomment-7064632646.md) |
| CPython 3.12, 3.13, 3.14 and 3.14t compile that module | [issuecomment-7066152058.md L25, L29-L32](../evidence/purba-parses-python-with-ruff/ruff-pin-probes/issuecomment-7066152058.md) |
| `/Cargo.toml` pins `ruff_python_parser`, `ruff_python_ast`, `ruff_text_size` and `ruff_source_file` at `=0.0.23`, and turns on the feature `stacker` of `ruff_python_parser` | [Cargo.toml L19-L22 at 0fb42c27](../evidence/purba-parses-python-with-ruff/manifest-pinning-ruff/Cargo.toml#L19-L22) |
| `purba-selection` names `ruff_text_size` | [`crates/selection/Cargo.toml` L13 at `af978a83`](https://github.com/kalonji-tools/purba/blob/af978a83/crates/selection/Cargo.toml#L13) |

## Considered Options

- **`rustpython-parser`.** It is not stale, it is abandoned, and it says so in three independent places. Its README now reads "superseded by". Its maintainer stated the repository will not be maintained and confirmed this covers the crate. The interpreter it was built for migrated onto a fork of ruff's parser and keeps no reference to it. The consequences are present rather than prospective: it declares no grammar version anywhere and fails outright on 7 of 774 CPython 3.14 source files.

Anyone re-checking the rejected crate will find a repository whose metadata says it is not archived, with a recent commit.
The evidence is in its issues and its README, not in repository metadata.

## Decision Outcome

**Reach:** `/Cargo.toml` `crates/**` `/.cargo/deny.toml` `/.cargo/clippy.toml` `tests/skeleton.bats`

**Area:** parsing

**purba parses with four ruff crates behind a thin parsing seam.**
The API of `ruff_python_parser` is not meaningfully unstable for this use.
Across six published versions over ten weeks the whole surface a prescan touches is byte-identical.
That surface is the parse entry point, its options and result types, all 25 statement and 33 expression variants, and every visitor trait.
The churn sits in peripheral helpers.

The lexer that parsing also calls, `lex` and `Lexer::current_range`, is outside that measured surface.
`[workspace.dependencies]` pins each crate it names exactly at `=0.0.23`.

`[workspace.dependencies]` turns on the feature `stacker` of `ruff_python_parser`.
With the feature, ruff's parser grows the stack while it parses a module that nests deep.
From `0.0.19` the feature is off by default.
Without it, purba's test of a module that nests deeper than its stack aborts with a stack overflow.

Fixtures reads the source of a fixture with Python's `ast`, to name the line of its `def` and the annotation of a parameter.
[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) holds that exception.

[Parsing refuses a module that opens a bracket inside 200 others](parsing-refuses-a-module-that-opens-a-bracket-inside-200-others.md#decision-outcome) and [parsing refuses a module whose chain of operators reaches 6,000](parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md#decision-outcome) hold the refusals of the deep modules that the feature does not keep from an overflow.

| crate | what the seam needs from it |
|---|---|
| `ruff_python_parser` | the parse entry point, and its lexer: `lex` and `Lexer::current_range` |
| `ruff_python_ast` | the AST the seam returns |
| `ruff_text_size` | the `Ranged` trait. `Expr::range()` does not resolve without it |
| `ruff_source_file` | `LineIndex`, so that a byte offset becomes a line and a column |

The manifest names them at the call site that first uses one, and not ahead of it.
Each ruff crate requires the others at its own version, so the pin also holds a crate that the manifest does not name yet.
Cargo reports most dependencies that nothing calls.
Nobody can suppress that report for one dependency alone.
Cargo misses some ruff crates that nothing calls, so the reviewer checks each one.

Parsing gives ruff's AST of a module through a thin seam, with the module's facts beside it.
Selection judges from the facts, and assertion takes the AST.
[Parsing matches the shape of each expectation in Rust, on ruff's AST](parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast.md#decision-outcome) holds how parsing reads an expectation in that AST.
[Command lends one parse to selection and assertion](command-lends-one-parse-to-selection-and-assertion.md) holds who asks for the AST, and when.
[Each fact about a run is found once, by the part that sees it, and crosses as plain data](each-fact-is-found-once-by-the-part-that-sees-it.md#decision-outcome) holds why parsing finds the facts that selection and assertion read.
Holding that seam keeps even a late reversal a one-decision change.

Parsing returns a syntax error as an error, not a panic, because a file that fails to parse is a project error, not a crash.
[Parsing hands on no tree that ruff recovered](parsing-hands-on-no-tree-that-ruff-recovered.md#decision-outcome) says what that error holds.
MSRV is the upgrade clock, not the API.

**A coder raises the pin by hand, when one of three triggers fires.**

- A supported CPython has syntax that the pinned parser refuses.
- purba needs a fix in the parser.
- The minimum Rust version requires it.

Each raise moves the four crates together.
It takes these steps:

1. Compare the surface that purba calls between the two versions, as the pin check did, in [issuecomment-6146303766.md L5-L13](../evidence/purba-parses-python-with-ruff/ruff-pin-check/issuecomment-6146303766.md).
2. Edit each licence exception in `.cargo/deny.toml` that `mise run lint:licences` names.
3. List again in `.cargo/clippy.toml` each function of `ruff_python_parser` that parses.
4. Add the new pin to the table below.

The version mapping belongs here, because the patch number is a release counter and not a change signal:

| pin | ruff release |
|---|---|
| `0.0.2` | 0.15.19 |
| `0.0.12` | 0.16.6 |
| `0.0.17` | 0.17.0 |
| `0.0.23` | 0.17.6 |

There is no `0.0.1`, and the mapping is not arithmetic.

**Downside:**

- **The publisher commits to nothing.** These crates first reached the registry eleven weeks before this decision, published so another project could consume them. No policy statement commits their publisher to a continuation. Confidence over the measured window is high and extrapolating is not.
- **MSRV moves about every six weeks**, three times in ten weeks, and each move is a pin somebody has to raise.
- **The dependency count is higher**, at 61 transitive against 45, and four direct crates to name against one.
- **Nothing notices a new ruff release.** A trigger reaches the coder only when they meet it.
- **ruff and CPython count a tab to different columns.** ruff counts a tab to the next multiple of 2 columns. CPython counts it to the next multiple of 8. Parsing refuses a module whose lines indent alike at 8 columns to a tab and unlike at 2, such as `if x:`, then ` \t \tpass`, then `  \t\tpass`. CPython compiles it.

Being wrong here is survivable, and being wrong the other way is not:

| | the failure | loud | deferrable | bounded |
|---|---|---|---|---|
| ruff | an API break | yes, a compile error | yes, the pin is exact | yes, 6 symbols in 10 weeks |
| the rejected crate | a file does not parse | no | no, already true | no, nobody maintains it |

[One manifest declares each package](one-manifest-declares-each-package.md) names the file that holds the toolchain and [purba meets the next trait solver before it stabilizes](purba-meets-the-next-trait-solver-before-it-stabilizes.md) names the channel.
A raised MSRV is read against those, and not against a pin in this repository.

## Confirmation

The pin is exact.
Cargo treats a `0.0.x` requirement as `>=0.0.x, <0.0.(x+1)`, verified by an update that did not move a pinned requirement, so the forced upgrade cadence is none.
`=` therefore states that intent and does not change it.

`/Cargo.toml` pins `ruff_python_parser`, `ruff_python_ast`, `ruff_text_size` and `ruff_source_file` at `=0.0.23`.
It turns on the feature `stacker` of `ruff_python_parser`.

| pinned crate | the crates that name it |
|---|---|
| `ruff_python_parser` | `purba-parsing` |
| `ruff_python_ast` | `purba-parsing`, `purba-selection`, `purba-assertion` |
| `ruff_text_size` | `purba-parsing`, `purba-selection`, `purba-assertion` |
| `ruff_source_file` | `purba-parsing` |

`mise run test:rust` runs the tests in `crates/parsing/tests/parse.rs`, which parse a module through `purba-parsing`, and check that parsing refuses a module with a syntax error.
Without `stacker`, its test of a module that nests deeper than its stack and does not parse aborts with a stack overflow.
It also runs the tests in `crates/assertion/tests/rewrite.rs`, which rewrite a module at the ranges of its nodes.
`mise run lint:licences` reads the exceptions in `.cargo/deny.toml`, and refuses one that no crate uses.

Cargo refused an unused `itoa` in `purba`.
It passed `ruff_text_size` and `ruff_source_file` in `purba-parsing`, when nothing there called either.

The `.cargo_vcs_info.json` of each pinned version names the commit of a ruff tag.
That tag is the ruff release in the row of that pin.
A prescan turns the choice of parser into a fitness function, and counts parse failures against a corpus.

## Evidence

- **[manifest-pinning-ruff](../evidence/purba-parses-python-with-ruff/manifest-pinning-ruff/).** purba's workspace manifest, which names the shared dependencies of its crates, ruff among them, and their lints. It is the manifest after a fix that raised ruff to 0.0.23, with its stack growth.
- **[ruff-pin-probes](../evidence/purba-parses-python-with-ruff/ruff-pin-probes/).** The agent's two probes on [Does purba run a module with `match` after `;`, a bare `raise;`, or mixed tabs, as CPython does?](https://github.com/kalonji-tools/purba/issues/1144), as they read on 2026-11-21. The first builds purba on `537a9e2d` at three pins of ruff, and runs it on three modules that `compile()` passes. The second finds the ruff tag of each pin's commit, and compiles `test_tabs.py` on four CPython builds.
- **[stack-overflow-probes](../evidence/purba-parses-python-with-ruff/stack-overflow-probes/).** The agent's probes on the pull request [fix: refuse a module whose chain of operators reaches 6,000](https://github.com/kalonji-tools/purba/pull/1199), as they read on 2026-11-23. On a clone of `de5cd02b`, they give a `t"…"` literal that chains 6,000 operators to a wheel and to four CPython builds. They also measure the stack that a target of 5,999 `-` needs, and run the test of `test_deep_broken.py` with and without `stacker`.
- **[ruff-pin-check](../evidence/purba-parses-python-with-ruff/ruff-pin-check/).** The agent's check of the first pin on [How can purba depend on ruff's Python parser?](https://github.com/kalonji-tools/purba/issues/538), as it read on 2026-10-13. It reads the published `.crate` files of `0.0.12` and `0.0.17`, and compares their minimum Rust versions and five parts of their surface. Of the five, only the fields of the expression nodes change: `ExprCompare` holds `operands` in place of `left` and `comparators`.
