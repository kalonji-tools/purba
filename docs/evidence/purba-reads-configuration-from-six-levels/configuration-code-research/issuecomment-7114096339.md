## Resolved

[`research/configuration-patterns.md` at `82fadc8c`](https://github.com/kalonji-tools/purba/blob/82fadc8c4800dd3f8b79b30df0e1bfae1f6e944c/research/configuration-patterns.md), on the branch `research/configuration-patterns`. The branch is never merged. A sketch of each home, and the probes, are in [`research/configuration-patterns/`](https://github.com/kalonji-tools/purba/tree/82fadc8c4800dd3f8b79b30df0e1bfae1f6e944c/research/configuration-patterns).

- **ruff and uv resolve beside the binary, and hand each consumer a typed struct.** The consumer's crate declares the type, and the configuration's crate depends on it: `ruff_workspace` on `ruff_linter`, and `uv-settings` on `uv-configuration` and the other type crates.
- **cargo and cargo-nextest keep the mechanism and nearly every value in one place.** cargo-nextest's `config` module imports its consumers' types, so the dependency runs both ways inside one crate.
- **The four crates, `config`, `figment`, `confique` and `schematic`, hold only the mechanism.** Each states the order as the order in which the sources are added. None meets all six rules without code of purba's own.
- **No tool or crate names the nearest dial for an unknown key.** Each one lists every field, or names none.
- **Only `schematic` keeps the cap's own rule out of the box**, through a merge function on one field. It puts the environment above every source, which breaks rule 5. `config` puts each override above every source. `confique` keeps no level for a value.
- **Rule 3, a level closed to a value, is hand-written** in uv, cargo and cargo-nextest, and no crate has it.
- **`lint:wiring` lets a crate of the concern use no `purba-*` crate**, not even `purba-errors`. Such a crate cannot read the level in code itself, because that needs selection.
- **Of the four homes,** command resolving the values has the most precedent (ruff, uv, and #1213's prototype). A crate of the concern that each part declares its dials to is the one concern crate that keeps each value's meaning in its part, as the errors precedent and figment's guide for library authors do. A crate that holds every dial moves each value's meaning out of its part. No tool lets each part read its own values.

The body of this issue first listed the order as the command line, the environment, code, the project, the user, the system. With rules 4 and 5, that formed a cycle for a dial that code sets. The body now lists code, the command line, the environment, the project, the user, the system, and the file says so.

### Red team

| claim | check | result |
|---|---|---|
| a crate of a concern may use no `purba-*` crate | read `concern-uses-part` in `scripts/check-wiring.sh` at `9e221a74` | it refuses a concern's crate whose `uses` is not empty |
| ruff's and uv's configuration crates depend on the crates of the types | the `Cargo.toml` of each crate, read at the tags `0.17.6` and `0.13.7` | `ruff_workspace` names `ruff_linter`, and `ruff_linter` does not name `ruff_workspace`; `uv-settings` names `uv-configuration` and `uv-distribution-types`, and `uv-resolver` does not name `uv-settings` |
| cargo-nextest's `config` imports its consumers' types | `nextest-runner/src/config/core/imp.rs` | it imports `list::TestList` and `reporter::StatusLevel` |
| `schematic` puts the environment over the sources | `loader.rs` L219-L235 at `5b426874` | "Environment variables go over the sources" |
| `config` loads each override last | `builder.rs` L13-L15 at `f14a0442` | "Overrides are always loaded last, thus cannot be overridden" |

Not checked again: the runs of the four crates' probes, and the line numbers in the permalinks that the file names as approximate.

Assisted-by: Claude:claude-opus-5-5
