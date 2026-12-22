# Every crate lives under crates/

## Context and Problem Statement

[Each part is a crate](each-part-is-a-crate.md#decision-outcome) makes purba a workspace of crates.
Today the crate that builds the extension module is the package at the root, with its code in `src/`.
Records reach product code through `src/**`.
`.config/gates` marks `src/**` for Build.
`.config/readers` binds `src/**` to its readers.
Each predates any product code outside `src/`.

| fact | source |
|---|---|
| with a package at the root, bare `cargo test` ran that crate alone, and `test:rust` ran none of the three tests and exited 0 | [issuecomment-6168468953.md L33, L35, L37, L42](../evidence/every-crate-lives-under-crates/boundary-layouts-decision/issuecomment-6168468953.md) |
| with a root that holds only the workspace, bare `cargo test` ran every crate | [issuecomment-6168468953.md L49, L53](../evidence/every-crate-lives-under-crates/boundary-layouts-decision/issuecomment-6168468953.md) |
| `cargo clippy` and `cargo fmt` refused a breach inside a member crate | [issuecomment-6168468953.md L33, L35, L38, L42](../evidence/every-crate-lives-under-crates/boundary-layouts-decision/issuecomment-6168468953.md) |
| once `.config/gates` and `.config/readers` named each directory, `src/<part>/` and `crates/` passed the same tasks, and a change inside a part named as many records | [issuecomment-6168468953.md L47, L49, L51, L54-L55](../evidence/every-crate-lives-under-crates/boundary-layouts-decision/issuecomment-6168468953.md) |
| a member without `[lints] workspace = true` took the default lint levels, and cargo warned of it and exited 0 | [issuecomment-6170716506.md L9-L12, L14](../evidence/every-crate-lives-under-crates/boundary-layouts-decision/issuecomment-6170716506.md) |
| at a root that holds only the workspace, with another member that has a library, `cargo test --doc` warned on a bare cdylib and exited 0, and `cargo test --doc -p purba` exited 101 | [issuecomment-6170716506.md L3, L18-L23](../evidence/every-crate-lives-under-crates/boundary-layouts-decision/issuecomment-6170716506.md) |
| `release.sh` reads purba's version from the `[package]` table of `Cargo.toml` | [`.github/scripts/release.sh` at the base](https://github.com/kalonji-tools/purba/blob/499a8c8d777921b4e035ee35e4ff208dbc7e1bf7/.github/scripts/release.sh#L25) |
| `check-links.sh` checks a cited path only under `docs`, `scripts`, `src`, `.github` and `.config` | [`scripts/check-links.sh` at the base](https://github.com/kalonji-tools/purba/blob/499a8c8d777921b4e035ee35e4ff208dbc7e1bf7/scripts/check-links.sh#L120) |

## Considered Options

- **`src/<part>/`, beside the crate of the extension module in `src/`.** Bare `cargo test` reaches the parts only through `default-members`.
- **`crates/<part>/`, with the crate of the extension module in `src/`.** Each record about product code names two patterns.
- **The registration in the pull request that records this.** `crates/**` matches no file until the code moves. Until then, `src/lib.rs` falls outside each record that names `crates/**`.

## Decision Outcome

**Reach:** `/Cargo.toml` `/.cargo/config.toml` `crates/**` `/pyproject.toml` `/.config/gates` `/.config/readers` `/.config/tasks.toml` `scripts/check-links.sh` `.github/scripts/release.sh`

**Area:** tooling, design

**Every crate lives under `crates/`, beside a root manifest that holds only the workspace.**
Bare `cargo test` reaches every crate with no setting.

| file | what it holds |
|---|---|
| `/Cargo.toml` | `[workspace]`, `[workspace.package]`, `[workspace.dependencies]` and `[workspace.lints]` |
| `crates/purba/Cargo.toml` | the `[package]` of the crate that builds the extension module, with its version, `crate-type` and `extension-module` |
| `crates/<part>/Cargo.toml` | the `[package]` of a part, and `[lints] workspace = true` |

- **The lint tables of today's `Cargo.toml` move to `[workspace.lints]`.** Each member takes them with `[lints] workspace = true`.
- **`.cargo/config.toml` sets `warnings = "deny"` under `[build]`.** Cargo warns of a member that leaves out `[lints] workspace = true`, so each cargo command refuses that member.
- **The slice that moves `src/lib.rs` into `crates/purba/` registers `crates/`.** In the same pull request, each change below lands.
  - `src/` leaves the tree, because no file stays in it.
  - Each reach that names `src/**` names `crates/**`.
  - Each reach that names `/Cargo.toml` for a fact of the extension module names `crates/purba/Cargo.toml`.
  - `.config/gates` and `.config/readers` name `crates/**` in place of `src/**`.
  - `scripts/check-links.sh` checks a cited path under `crates/`.
  - `test:rust` also runs the doc tests of `purba` by name, so that a bare cdylib still fails.
  - `release.sh` reads the version from `crates/purba/Cargo.toml`.
  - `pyproject.toml` names `manifest-path` under `[tool.maturin]`.

**Downside:**

- **A member with its own `[lints]` table takes only the levels it names.** Cargo does not warn of it, so no gate refuses it.
- **Each new warning of cargo refuses each cargo command.** A newer nightly that warns of something new turns every cargo task red.
- **The facts of the extension module leave the root manifest.** A reader of `/Cargo.toml` finds the version, `crate-type` and features in `crates/purba/Cargo.toml`.

## Confirmation

`/Cargo.toml` names `members = ["crates/*"]`, so a crate elsewhere is not a member of the workspace.
Three commands refused a crate at `tools/stray/`:

| what | result |
|---|---|
| `mise run lint:gates` | exit 1: `.config/gates` marks none of its files |
| `mise run lint:readers` | exit 1: its `src/lib.rs` reaches no actor |
| `cargo check` inside it | exit 101: "current package believes it's in a workspace when it's not" |

`mise run lint:rust` and `mise run test:rust` exited 0, because neither builds a crate that is not a member.
A change that marks the crate's directory in `.config/gates` and `.config/readers` passes `lint:gates` and `lint:readers`.
The reviewer then reads where the crate lives.

Each cargo command refused a member of the workspace without `[lints] workspace = true`, and passed it once it had the table:

| what | without the table | with it |
|---|---|---|
| `mise run lint:rust` | exit 101: "missing `[lints]` to inherit `[workspace.lints]`", then "warnings are denied by `build.warnings` configuration" | exit 0 |
| `mise run test:rust` | exit 101: the same two lines | exit 0 |

`missing_lints_inheritance = "deny"` under `[workspace.lints.cargo]` refused nothing, because cargo reads that level from the member's own `[lints]` table.

## Evidence

- **[boundary-layouts-decision](../evidence/every-crate-lives-under-crates/boundary-layouts-decision/).** The agent's resolution and its two later probes on [How do three layouts of a part's boundary compare when the walking skeleton and purba's own tasks run on them?](https://github.com/kalonji-tools/purba/issues/556), as they read on 2026-10-14. The resolution shows that bare `cargo test` reaches every crate under a root that holds the workspace alone, or through `default-members`. The probes run `cargo clippy` on a member with and without `[lints] workspace = true`, and `cargo test --doc` on a bare cdylib.
