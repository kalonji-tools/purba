## Resolution

All three layouts run the skeleton's `test_a.py` from an installed wheel, print its three lines, exit 1, and never import `test_b.py`. They differ at the boundary. Only **a crate for each part** refuses an arrow the diagram does not draw: the compiler stops at the `use` until the part's `Cargo.toml` names the other part, and `cargo metadata` then shows the arrow. In the two module layouts, the arrow builds, and a grep reads it only when the `use` names one part.

The [prototype](https://github.com/kalonji-tools/purba/tree/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a) holds the three layouts: [`one-crate/`](https://github.com/kalonji-tools/purba/tree/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a/one-crate), [`cli-lib-core/`](https://github.com/kalonji-tools/purba/tree/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a/cli-lib-core) and [`crate-per-part/`](https://github.com/kalonji-tools/purba/tree/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a/crate-per-part), and [`crates-virtual/`](https://github.com/kalonji-tools/purba/tree/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a/crates-virtual) puts every crate under `crates/`. [`generate.sh`](https://github.com/kalonji-tools/purba/blob/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a/generate.sh) derives the others from `one-crate/`, so the part code is the same in each. [`check-wiring.sh`](https://github.com/kalonji-tools/purba/blob/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a/check-wiring.sh) compares the arrows in the code with the `mermaid` fence in `LANDSCAPE.md`. [`measure.sh`](https://github.com/kalonji-tools/purba/blob/95202c31bcadb9b61ac6c826aa5211d5e47cbb6a/measure.sh) reruns every table below.

```
 ONE CRATE                 CLI / LIB / CORE                CRATE PER PART
 purba  #[pymodule], _main purba  #[pymodule], _main       purba  #[pymodule], _main
        mod command        cli    command                  src/command    src/dispatch
        mod selection ...  core   mod selection ...        src/selection  src/execution  (PyO3)
        (every part)              (seven parts)            src/parsing    src/assertion  (PyO3)
                                                           src/fixtures   src/reporting
```

### An arrow the diagram does not draw: reporting uses selection

| probe | one crate | cli, lib and core | a crate for each part |
|---|---|---|---|
| the code alone | builds | builds | `E0432: unresolved import` |
| the code, and reporting's `Cargo.toml` names selection | | | builds, and `check-wiring.sh` names the arrow |
| the same arrow in a grouped `use crate::{execution, selection}` | builds, and `check-wiring.sh` misses it | builds, and `check-wiring.sh` misses it | |
| reporting reaches fixtures through a `pub use` in execution | | | builds, and `check-wiring.sh` misses it |

### Which test binaries need `libpython` on Linux

| layout | needs it | loads without it |
|---|---|---|
| one crate | the one binary, which holds selection's test too | |
| cli, lib and core | core | cli, purba |
| a crate for each part | execution, whose test calls Python | the seven others, among them assertion, whose test does not call Python |

### `main`'s tasks with the layout in place of `src/` and `Cargo.toml`

| task | one crate | cli, lib and core | a crate for each part, in `src/<part>/` |
|---|---|---|---|
| `test:rust` | exit 127: `libpython` not found | exit 0, 0 of 3 tests run | exit 0, 0 of 3 tests run |
| `lint:rust` refuses a clippy breach and a format breach inside selection | yes | yes | yes |
| `lint:gates`, `lint:manifests`, `lint:licences` | pass | pass | pass |
| records that `list:records` names for a change inside selection | 11 | 11 | 11 |

- **Bare `cargo test` runs only the root crate of a workspace whose root is a package.** `test:rust` passes while it runs none of the parts' tests. `cargo clippy` and `cargo fmt` reach the members. `default-members = [".", "src/*"]` makes bare `cargo test` run all nine crates.
- **The `libpython` failure of one crate is the one the map already names.** `test:rust` gives the test binary the path to `libpython` on macOS alone.

### Where the crates live, each directory registered first

`.config/gates` and the reach of 10 records name `src/**`, because `src/` held all the code when they were written. Each directory below first gets what `main` must change for it to be read as `src/` is read today. Then `main`'s tasks run.

| | `src/<part>/` | `crates/<part>/`, the extension module in `src/` | `crates/` alone, with a root manifest that holds only the workspace |
|---|---|---|---|
| registration outside the code | `default-members` in `Cargo.toml` | 10 reaches gain `crates/**`, `.config/gates` gains a line, and `default-members` | 10 reaches name `crates/**`, `.config/gates`, `release.sh` reads `crates/purba/Cargo.toml`, `pyproject.toml` names `manifest-path` |
| what a record about product code names | `src/**` | `src/**` and `crates/**` | `crates/**` |
| bare `cargo test` reaches every crate | through `default-members` | through `default-members` | with no setting |
| `lint:rust`, `test:rust` with `libpython` on the path, `lint:gates`, `lint:records`, `lint:manifests`, `lint:licences`, `maturin build` | pass | pass | pass |
| records named for a change inside selection | 11 | 11 | 11 |
| a change in the extension module's manifest names [the crate carries an rlib](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/the-crate-carries-an-rlib.md) | yes, through the link in its comment | yes | yes |
| a change in parsing's manifest names [one manifest declares each package](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/one-manifest-declares-each-package.md) | no | no | no |

- **Unregistered, `crates/` fails `lint:gates`, and a change inside a part names 1 record instead of 11.** That is registration, and not the directory.
- **A part's manifest falls outside the reach of `one manifest declares each package` in each directory,** because that reach names `/Cargo.toml` alone.

[How does a part's boundary show in the tree?](https://github.com/kalonji-tools/purba/issues/537) chooses the layout, with these as evidence.

Assisted-by: Claude:claude-opus-5-5
