## Spec correction 3

This replaces one sentence of [the spec](https://github.com/kalonji-tools/purba/issues/1307#issuecomment-7261827415), and links what decides three more claims, two of them in [the spec correction](https://github.com/kalonji-tools/purba/issues/1307#issuecomment-7262173080). The second post pass of [the pull request](https://github.com/kalonji-tools/purba/pull/1315) found each.

- **"The change adds an item to query's interface, so it follows TDD."** The reason was wrong. [An implementation follows test-driven development, L33-L34](https://github.com/kalonji-tools/purba/blob/55d5068b/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L33-L34) asks for TDD wherever a runner executes the change, and `cargo test` runs the Rust of each crate. The change follows TDD for that reason.
- **"Command does not call it then: it removes the file."** [command lib.rs L248-L255](https://github.com/kalonji-tools/purba/blob/55d5068b/crates/command/src/lib.rs#L248-L255) removes the file when there is no failure, and returns before the write.
- **"No check sees the arrow".** The spec correction linked why the check of the wiring cannot see it. On `991ee2b3`, `mise run lint:wiring` exits 0, and `git grep -n 'pub use' 991ee2b3 -- scripts .github` prints nothing.
- **"The type of the issue was set after it, at 20:07:43Z."** `gh api repos/kalonji-tools/purba/issues/1307/timeline --jq '.[]|select(.event=="issue_type_added")|.created_at'` prints `2026-11-29T20:07:43Z`.

Assisted-by: Claude:claude-opus-5-5
