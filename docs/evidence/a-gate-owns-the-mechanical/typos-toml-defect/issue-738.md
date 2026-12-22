## Task

**Make the record name the files that typos never reads.**
File: `docs/decisions/a-gate-owns-the-mechanical.md`

**Done when** the record names each tracked file that `typos` skips, and a misspelling planted in a `Cargo.toml` behaves as the record says it does.

## The claim that is false

[`docs/decisions/a-gate-owns-the-mechanical.md`](https://github.com/kalonji-tools/purba/blob/02bb280/docs/decisions/a-gate-owns-the-mechanical.md?plain=1#L40-L41) says:

> `typos` writes in every file except a generated one.
> The Downside below names what that costs.

`typos` also skips each file named like one of its own configuration files. purba tracks 11 of them: the root `Cargo.toml`, the `Cargo.toml` of each of the nine crates, and `pyproject.toml`. None of them is generated.

## What it actually does

typos' source at [`crates/typos-cli/src/file.rs` L942-L951](https://github.com/crate-ci/typos/blob/v1.50.2/crates/typos-cli/src/file.rs#L942-L951) skips a file whose name is in [`SUPPORTED_FILE_NAMES`](https://github.com/crate-ci/typos/blob/v1.50.2/crates/typos-cli/src/config.rs#L9-L15): `typos.toml`, `_typos.toml`, `.typos.toml`, `Cargo.toml` and `pyproject.toml`.

```rust
log::debug!(
    "{}: skipping potential config file as it may have typos",
```

Against `main` at `02bb280`, with typos-cli 1.50.2 from `.config/mise.toml`:

```
$ git ls-files | wc -l
228
$ git ls-files -z | xargs -0 mise x -- typos --files | wc -l
217
$ comm -23 <(git ls-files | sort) <(git ls-files -z | xargs -0 mise x -- typos --files | sed 's#^\./##' | sort)
Cargo.toml
crates/assertion/Cargo.toml
crates/command/Cargo.toml
crates/dispatch/Cargo.toml
crates/execution/Cargo.toml
crates/fixtures/Cargo.toml
crates/parsing/Cargo.toml
crates/purba/Cargo.toml
crates/reporting/Cargo.toml
crates/selection/Cargo.toml
pyproject.toml
```

With `# recieve` appended to `Cargo.toml`, both `typos --diff Cargo.toml` and `typos --diff .` print nothing. The same bytes saved as `other.toml` print the fix.

The record's lock files are a separate case: `Cargo.lock` and `.config/mise.lock` appear in the 217, and the record already says that typos sets `check-file = false` for them.

## Where it came from

Found while specifying [The typos hook corrupts a binary file, and the record names no such cost](https://github.com/kalonji-tools/purba/issues/737). The spec compared the files typos reads with and without `--force-exclude`, and both lists left out the same 11 files. That issue rewrites the same sentence of the record, for binary files.

Assisted-by: Claude:claude-opus-5-5
