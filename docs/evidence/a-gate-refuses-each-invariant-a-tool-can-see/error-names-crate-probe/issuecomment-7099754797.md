## Probe: who may build an outcome and an internal error, and what reporting links

Head: `58a26a24`. The tree under `crates/` and `.cargo/` is the same at `bb9b0428`.

Reporting gains this function, which is reverted after:

```rust
pub fn probe_forge() -> (Outcome, Error) {
    (
        Outcome::new(Kind::Passed),
        Error::internal(purba_errors::panic::Caught {
            part: "reporting".to_owned(),
            message: "forged".to_owned(),
        }),
    )
}
```

```
$ mise exec -- cargo clippy -p purba-reporting
error: use of a disallowed method `purba_errors::Outcome::new`
error: use of a disallowed method `purba_errors::Error::internal`
error: could not compile `purba-reporting` (lib) due to 2 previous errors
exit 101
```

Without the function:

```
$ mise exec -- cargo tree -p purba-reporting -e normal --prefix none | sort -u
proc-macro2 v1.0.107
proc-macro2 v1.0.107 (*)
purba-errors v0.0.0 (…/crates/errors)
purba-reporting v0.0.0 (…/crates/reporting)
quote v1.0.47
quote v1.0.47 (*)
serde_core v1.0.229
serde_derive v1.0.229 (proc-macro)
serde v1.0.229
syn v3.0.9
unicode-ident v1.0.24
```

It lists no `pyo3` and no `libc`.

Assisted-by: Claude:claude-opus-5-5
