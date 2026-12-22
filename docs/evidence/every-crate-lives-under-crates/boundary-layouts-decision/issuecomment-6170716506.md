## Two probes after the resolution

Both run on a copy of [`crates-virtual/`](https://github.com/kalonji-tools/purba/tree/72a5610220b1bb658a4d7ed3ba24ee28ec48133c/crates-virtual), a root that holds only the workspace. [`measure.sh clippy doctest`](https://github.com/kalonji-tools/purba/blob/72a5610220b1bb658a4d7ed3ba24ee28ec48133c/measure.sh#L245-L266) reruns them.

### A `clippy.toml` at the root, and a member crate

The root `clippy.toml` disallows `std::fs::read_to_string`, which `purba-command` calls.

| command's manifest | `cargo clippy` |
|---|---|
| takes the workspace's lints, `[lints] workspace = true` | exit 101: `error: use of a disallowed method`, at `crates/command/src/lib.rs:10:22` |
| leaves `[lints] workspace = true` out | exit 0: `warning: missing [lints] to inherit [workspace.lints]` (`cargo::missing_lints_inheritance`, `warn` by default), and `warning: use of a disallowed method` |

In a manual run that `measure.sh` does not repeat, `missing_lints_inheritance = "deny"` under `[workspace.lints.cargo]` did not change the second row: a member that takes no workspace lint does not take that one either.

### The doc tests of a bare cdylib

`crates/purba/Cargo.toml` names `crate-type = ["cdylib"]`, with no `rlib`.

| command | result |
|---|---|
| `cargo test --doc` at the root | exit 0: `warning: doc tests are not supported for crate type(s) cdylib in package purba` |
| `cargo test --doc -p purba` | exit 101: `error: no library targets found in package purba` |

Assisted-by: Claude:claude-opus-5-5
