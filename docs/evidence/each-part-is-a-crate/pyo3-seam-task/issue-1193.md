## Task

**Let a crate name pyo3 only when the line of the Rust/Python seam names its part.**
Files: `scripts/check-wiring.sh`, `scripts/test/check-wiring.bats`, and the records below.

**Done when:**

- `mise run lint:wiring` refuses a crate that names pyo3 in its normal or build dependencies, when the seam's line in `LANDSCAPE.md` does not name its part.
- It ignores pyo3 in `[dev-dependencies]`, and it skips the crate `purba`, as it does today.
- It passes on `main`. The bats file runs the rule red and green.

This answers Q8 of [#1191](https://github.com/kalonji-tools/purba/issues/1191).

## The claim the gate does not hold

[A concern is what no part can own, L50-L52 at `0f560edd`](https://github.com/kalonji-tools/purba/blob/0f560edd/docs/decisions/a-concern-is-what-no-part-can-own.md?plain=1#L50-L52) says:

> **A part crosses the seam when its job needs a live Python object.**
> Command takes the arguments and returns an exit code, both data, so it does not cross the seam.
> Dispatch and reporting pass data, so neither crosses it.

[Each part is a crate, L41](https://github.com/kalonji-tools/purba/blob/0f560edd/docs/decisions/each-part-is-a-crate.md?plain=1#L41) makes PyO3 "a dependency of each part that crosses the seam".
[The seam's line in `LANDSCAPE.md`, L155](https://github.com/kalonji-tools/purba/blob/0f560edd/LANDSCAPE.md?plain=1#L155) names parsing, execution, fixtures and assertion.

## What the gates do today

I added `pyo3.workspace = true` to `crates/reporting/Cargo.toml` at `0f560edd`, and this item to `crates/reporting/src/lib.rs`:

```rust
/// PROBE: a live Python object in a part that does not cross the seam.
pub struct Probe(pub pyo3::Py<pyo3::PyAny>);
```

```
$ for t in lint:wiring lint:crates lint:licences lint:manifests lint:rust; do mise run -q $t; echo "$t exit=$?"; done
lint:wiring exit=0
lint:crates exit=0
lint:licences exit=0
lint:manifests exit=0
lint:rust exit=0
```

No gate refused it. I then removed it.

## A prototype of the rule

I built the rule on a local branch of a clone. Nothing was pushed. The rule adds one field to each crate that the gate reads from `cargo metadata`, and one refusal:

```jq
pyo3: any(.dependencies[]; .name == "pyo3" and .kind != "dev"),
…
($members[] | select(.pyo3) | select(.part | IN($seam[]) | not)
  | "off-seam\t\(.name) names pyo3, in \(.manifest)"),
```

`$seam` is the list of parts after ", in " in the first sentence of the seam's line.

| tree | the rule gives |
|---|---|
| `0f560edd` as it is | exit 0. The 10 tests of `check-wiring.bats` pass, and `lint:shell` passes. |
| `0f560edd`, with pyo3 in reporting as above | exit 1: `purba-reporting names pyo3, in crates/reporting/Cargo.toml` |

My first draft also counted `[dev-dependencies]`. It refused `purba-command` on `0f560edd`, because command's tests use `pyo3::Python` ([`crates/command/Cargo.toml` L18-L19](https://github.com/kalonji-tools/purba/blob/0f560edd/crates/command/Cargo.toml#L18-L19)). A test's own dependency is not the part's, so the rule skips the dev table.

## Records this lands in

- [Each part is a crate](https://github.com/kalonji-tools/purba/blob/0f560edd/docs/decisions/each-part-is-a-crate.md): the PyO3 row (L41), and a bullet beside "A check compares the arrows of the manifests with the diagram" (L66).
- [A concern is what no part can own](https://github.com/kalonji-tools/purba/blob/0f560edd/docs/decisions/a-concern-is-what-no-part-can-own.md): its seam rule (L50-L52) gains the gate that holds it.

## What it blocks

[The move of the names of an outcome and an error into `purba-errors`](https://github.com/kalonji-tools/purba/issues/1194) (#1191, Q1-Q7). That move holds "no pyo3" only while this rule refuses a pyo3 line in `purba-errors`.

Assisted-by: Claude:claude-opus-5-5
