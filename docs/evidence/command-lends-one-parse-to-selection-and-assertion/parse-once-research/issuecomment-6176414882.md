## Resolution

**No tool that was read passes one AST through callers that do not use it.** Each tool keeps one owner that every stage asks, or parses again where it needs the tree and caches the product. Between stages, ty and rust-analyzer pass a small plain handle, and resolve it against the tree that the owner holds. Most rewrites splice the source text at node ranges. The [findings](https://github.com/kalonji-tools/purba/issues/578#issuecomment-6176377324) and the [note on `research/ast-sharing`](https://github.com/kalonji-tools/purba/blob/72de47bd684dfad19af0bd979c206805a1ccf624/research/ast-sharing.md) hold the detail.

### Checked against the 0.0.17 crate source

| claim | result |
|---|---|
| The three crates come from commit `5b27c1cc` | confirmed in each `.cargo_vcs_info.json` |
| The parser writes `AtomicNodeIndex::NONE` into every node | confirmed: 148 writes, and no other value. The parser's own snapshots show `NodeIndex(None)` |
| `AtomicNodeIndex::set` is public and takes `&self` | confirmed |
| No AST node is serializable | confirmed: `serde` reaches only `PySourceType`, `Name` and `PythonVersion` |
| `find_node::covering_node` is public | confirmed |
| The lookup by index is purba's to build | **wrong**, see below |

### Correction

The note says that `get_by_index` sits behind a private module and a private constructor, so the lookup table is purba's to build. `ParsedModuleRef::get_by_index` is public, and so is the salsa query that hands one out:

```rust
ruff_db::parsed::parsed_module(db, file).load(db).get_by_index(index)
```

It needs a database that implements `ruff_db::Db`, which is `salsa::Database` plus `vendored()`, `system()` and `files()`. So a seventh pattern exists: **purba adopts ruff_db's database, the store ty uses**. Nobody has measured its cost in dependencies and licences.

[Which pattern lets purba's parts share one parsed AST?](https://github.com/kalonji-tools/purba/issues/580) chooses the pattern.

Assisted-by: Claude:claude-opus-5-5
