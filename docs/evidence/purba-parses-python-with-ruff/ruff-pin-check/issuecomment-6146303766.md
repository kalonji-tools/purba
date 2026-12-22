**Can the first pin be `0.0.17` and not `0.0.12`?** Two checks that the findings above did not make, read from the published `.crate` files of both versions. [A]

**Minimum Rust version.** `0.0.12` declares `rust-version = "1.96"`, and `0.0.17` declares `"1.97"`. purba's toolchain is `rustc 1.101.0-nightly (2026-10-11)`, so neither version blocks.

**The surface that [purba parses Python with ruff](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-parses-python-with-ruff.md#considered-options) calls byte-identical:**

| surface | `0.0.12` → `0.0.17` |
|---|---|
| the parse entry point, its options and its result types (`ruff_python_parser/src/lib.rs`) | byte-identical |
| `ruff_text_size` (`Ranged`) and `ruff_source_file` (`LineIndex`) | no source file differs |
| the names of the 25 statement variants and the 33 expression variants | identical |
| the methods of the visitor traits | identical; only the bodies of the `walk_*` functions change |
| the fields of the expression nodes | ⚠️ **changed** |

The changed fields:

- **`ExprCompare` drops `left` and `comparators`, and holds `operands` instead.** It gains `first_operand()`, `comparators()` and `as_single()`. Code that reads `left` does not compile on `0.0.17`.
- An `args` field changes from `Box<[Expr]>` to `ThinVec<Expr>`, and `generators` changes from `Vec` to `Box<[_]>`.
- An f-string's parts iterate as `FStringPartRef` and `FStringPartMut`, and not as `&FStringPart`.

**What it means.** The record's evidence holds for its own window, and it does not reach `0.0.17`: an expression node changed. The break is loud, because it is a compile error, as the record's table expects. `ExprCompare` is the node that assertion reads to show both sides of `assert a == b`. purba holds no ruff code yet, so pinning `0.0.17` first costs nothing now. Pinning `0.0.12` makes the first raise of the pin a rewrite of assertion.

The slice that first names a ruff crate decides the pin, and rewrites "pinned exactly at `=0.0.12`" if it pins another version.

<details><summary>Commands</summary>

```
curl -sfL https://static.crates.io/crates/<crate>/<crate>-<v>.crate | tar xz   # 4 crates × 0.0.12, 0.0.17
grep -H '^rust-version' */*/Cargo.toml
mise exec -- rustc --version          # in the purba checkout
diff -rq 0.0.12/<crate>/src 0.0.17/<crate>/src
diff -u .../visitor.rs .../visitor/transformer.rs
awk over `pub enum Stmt|Expr` in generated.rs → 25 / 33 variant names, diff empty
diff -u nodes.rs, generated.rs | grep '^[-+]\s*pub '
```
</details>

Assisted-by: Claude:claude-opus-5-5
