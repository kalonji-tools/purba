## Task

**Make the Rust format hook write its fix, as the record says a fixer does.**
Files: `prek.toml`, `docs/decisions/a-gate-owns-the-mechanical.md`

In `prek.toml`, the `cargo-fmt` hook runs the fixer:

```toml
name = "cargo fmt"
entry = "mise x -- cargo fmt"
```

`quality` keeps `fmt:check`, because CI cannot write. The record's Confirmation gains the hook's green and red run.

**Done when** each of these runs as stated:

- A commit that stages a misformatted `.rs` file stops, the file is then formatted, and the next commit passes.
- `mise run fmt:check` passes after that commit.
- `mise run records` passes on the rewritten record.

The reviewer chose to carry this in [#250](https://github.com/kalonji-tools/purba/pull/250) beside #251.

## The claim that is false

`docs/decisions/a-gate-owns-the-mechanical.md`, in its Decision Outcome:

> Where a fixer exists it writes, and a checker is not put in its place.

`cargo fmt` is that fixer, and the `fmt` task in `tasks.toml` runs it. The `cargo-fmt` hook in `prek.toml` runs `mise run fmt:check` instead. The shell hook beside it runs `mise run fmt:shell`, which writes.

## What it actually does

Against `main` at `df08873`, in a clone with the hooks installed:

```console
$ printf '\nfn   badly_spaced( ) {}\n' >> src/lib.rs
$ git add src/lib.rs && git commit -m "chore: probe the format hook (#219)"
cargo fmt --check........................................................Failed
$ tail -1 src/lib.rs
fn   badly_spaced( ) {}
```

The commit stops, and the file stays unformatted.

## Where it came from

Found while auditing [#250](https://github.com/kalonji-tools/purba/pull/250) against the records.

Assisted-by: Claude:claude-opus-5-5
