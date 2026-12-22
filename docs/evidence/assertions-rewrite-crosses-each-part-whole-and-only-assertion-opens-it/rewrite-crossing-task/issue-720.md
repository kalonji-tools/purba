## Task

**Carry assertion's `Rewrite` whole from command to assertion's `load`, and build it from source in each test of dispatch and execution.**
Files: `crates/parsing/src/lib.rs`, `crates/assertion/src/lib.rs`, `crates/assertion/tests/load.rs`, `crates/assertion/tests/rewrite.rs`, `crates/command/src/lib.rs`, `crates/dispatch/src/lib.rs`, `crates/dispatch/tests/hand.rs`, `crates/execution/src/lib.rs`, `crates/execution/tests/run.rs`, `crates/execution/tests/exit.rs`, `LANDSCAPE.md`, `docs/decisions/execution-calls-a-test-by-its-functions-name.md`, and a new record.

**Done when** no test outside assertion's crate writes `_purba_ran`, and a rename of the hook inside assertion fails no test of dispatch or execution. Replaced by https://github.com/kalonji-tools/purba/issues/720#issuecomment-6606541562

## Agreed

- Command hands dispatch the `Rewrite` that `purba_assertion::rewrite` returns, and `into_parts` goes.
- Execution's module holds the path and the `Rewrite`. Execution names the type in its interface with `pub use purba_assertion::Rewrite`, so dispatch carries it along its arrow to execution.
- `load` takes the path and `&Rewrite`.
- parsing gains `parse_source`, which takes the text of a module and no path. `parse` reads the file, then calls it.
- assertion gains `Rewrite::of_source`, which parses a text and rewrites it. The tests of dispatch and execution write a plain `assert`, and build each module through it.
- The two tests of `load.rs` that need a mark no rewrite makes move into assertion's own unit tests. Replaced by https://github.com/kalonji-tools/purba/issues/720#issuecomment-6606541562
- A new record answers how a rewrite crosses the parts. The identity record's row "what a module holds" and its option "The tests of each part then parse no module" are rewritten. Its Downside on a field that crosses three parts is replaced by the cost below. The messages of LANDSCAPE's sequence say "its rewrite" for "its texts".
- The person writes the signature, the body and the tests of `Rewrite::of_source`. Everything else is scaffolded. Replaced by https://github.com/kalonji-tools/purba/issues/720#issuecomment-6605559258

## Facts

- On `main` at `09618c5`, 20 lines write the hook by hand, each with a matching list of asserts: `crates/execution/tests/run.rs` 9, `crates/execution/tests/exit.rs` 4, `crates/dispatch/tests/hand.rs` 7.
- A rename of the hook inside assertion alone fails 11 tests of dispatch and execution, and 1 of command. The command test reads `binds _purba_ran`, which the tester sees.
- A prototype on `09618c5` carried the rewrite whole. No test outside assertion wrote the hook, the same rename failed no test of dispatch or execution, and a new field of `Rewrite` changed one file. `mise run test:rust`, `lint:rust` and `lint:wiring` passed.
- `mise run lint:wiring` refuses a dev-dependency of dispatch on assertion: "dispatch uses assertion, in crates/dispatch/Cargo.toml". It reads the manifests, so it does not see dispatch's tests build a `Rewrite` through execution. The new record names this as a cost.
- [Execution calls a test by its function's name, and reporting prints the identity it is given](https://github.com/kalonji-tools/purba/blob/09618c5/docs/decisions/execution-calls-a-test-by-its-functions-name.md#L51) lists under Downside: "A field of a module crosses from command to dispatch to execution. A new field edits each of them."
- In `crates/assertion/tests/load.rs`, `kept` returns the mark outside an assert, and `test_beyond` marks an index past its list of asserts.

## Out of scope

- Whether parsing's module carries the path it was read from. [Should parsing's module carry the path it was read from?](https://github.com/kalonji-tools/purba/issues/623) asks it, and `parse_source` gains a path only if it says so.
- The refusal text `binds _purba_ran`. It is what the tester reads.
- An arrow from dispatch to assertion. `lint:wiring` refuses it.

Assisted-by: Claude:claude-opus-5-5



