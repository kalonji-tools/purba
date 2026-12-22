## How 12 tools print an error of their own

The survey behind D4, D5 and D6 of [the spec](https://github.com/kalonji-tools/purba/issues/714#issuecomment-6521025709). A forked session read each row in source at the pinned ref ([A]), unless the row says otherwise. I re-read the ruff and Go rows in source.

| tool @ref | text | stream | names a tracker / version / backtrace | per run or per item | exit | source |
|---|---|---|---|---|---|---|
| rustc 1.99.1 | panic text, then `error: the compiler unexpectedly panicked. This is a bug`, `note: we would appreciate a bug report: {url}`, `note: rustc {ver} running on {triple}` | stderr | prefilled URL; version and triple; backtrace | per run, stops | 101 | [`rustc_driver_impl/src/lib.rs`](https://github.com/rust-lang/rust/blob/1.99.1/compiler/rustc_driver_impl/src/lib.rs#L1445-L1611) |
| clippy (rust 1.99.1) | rustc's text, and `note: Clippy version: {v}` | stderr | prefilled URL; version | per run, stops | 101 | [`driver.rs`](https://github.com/rust-lang/rust/blob/1.99.1/src/tools/clippy/src/driver.rs#L194-L206) |
| cargo (5f94df4) | `note: this is an unexpected cargo internal error`, `note: we would appreciate a bug report: …/cargo/issues/`, `note: cargo {ver}` | stderr | URL; version | per run, stops | 101 | [`src/lib.rs`](https://github.com/rust-lang/cargo/blob/5f94df4789f005f9a352888e8355ffc645b7ed0e/src/lib.rs#L195-L211) |
| ruff 0.17.3 | per file: `Panicked at {loc} when checking {path}`, `This indicates a bug in Ruff.`; once: `Panic during linting indicates a bug in Ruff. If you could open an issue at: …` | per file: the normal output; once: stderr | prefilled title; backtrace with `RUST_BACKTRACE=1` | per file, goes on; the request once a run | 2 | [`ruff/src/lib.rs`](https://github.com/astral-sh/ruff/blob/0.17.3/crates/ruff/src/lib.rs#L482-L494) |
| ty (ruff_db 0.17.3) | `Panicked at … when checking {file}`, `This indicates a bug in ty.`, the URL, `Platform: {os} {arch}`, `Version: {v}` | the normal output | prefilled title; version and platform | per file, goes on | [C] | [`diagnostic/mod.rs`](https://github.com/astral-sh/ruff/blob/0.17.3/crates/ruff_db/src/diagnostic/mod.rs#L104-L137) |
| uv 0.13.6 | `error: {chain}`; a panic gives Rust's text | stderr | none | per run, stops | 2; a panic aborts | [`uv/src/lib.rs`](https://github.com/astral-sh/uv/blob/0.13.6/crates/uv/src/lib.rs#L3130-L3170) |
| mypy v2.4.1 | `{file}:{line}: error: INTERNAL ERROR -- …`, `please report a bug at https://github.com/python/mypy/issues`, `version: {v}` | stderr | URL; version; traceback with `--show-traceback` | per run, stops | 2 | [`errors.py`](https://github.com/python/mypy/blob/v2.4.1/mypy/errors.py#L1324-L1398) |
| pytest 9.2.0 | `INTERNALERROR> {traceback line}` on each line | stdout | none; traceback | per run, stops | 3 | [`terminal.py`](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/terminal.py#L594-L597) |
| black 26.10.1 | `INTERNAL ERROR: Black {v} on Python ({impl}) {pyver} produced code that is not equivalent to the source. Please report a bug on https://github.com/psf/black/issues.` | stderr | URL; version and Python; a log file | per file, goes on | 123 | [`__init__.py`](https://github.com/psf/black/blob/26.10.1/src/black/__init__.py#L1830-L1894) |
| cargo-nextest 0.9.150 | `The application panicked (crashed).`, `Message: …`, `Location: …` | stderr | none | per run, stops | 101 | [`main.rs`](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.150/cargo-nextest/src/main.rs#L7) |
| pyright 1.1.414 | `An internal error occurred while type checking file "{file}": {stack}` | the console, and a diagnostic | none; the stack | per file, goes on | 1 | [`sourceFile.ts`](https://github.com/microsoft/pyright/blob/1.1.414/packages/pyright-internal/src/analyzer/sourceFile.ts#L1025-L1050) |
| Go `cmd/compile` go1.27.3 | `{pos}: internal compiler error: {msg}`, `Please file a bug report including a short program that triggers the error.`, `https://go.dev/issue/new`; nothing when a user error printed first | stdout | URL | per run, stops | 2 | [`base/print.go`](https://github.com/golang/go/blob/go1.27.3/src/cmd/compile/internal/base/print.go#L214-L239) |

| across the 12 | count |
|---|---|
| name a tracker | 8 |
| prefill it | 4 |
| print their version | 6 |
| print the platform | 3 |
| stop the run at the first such error | 8 |
| print a backtrace with no flag | 3 |

Assisted-by: Claude:claude-opus-5-5
