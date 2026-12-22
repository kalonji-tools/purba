## Question

Which part holds the names that a test imports from purba, such as `use`, `raises` and `@purba.skip_if`?

## What is open

- [`CONTEXT.md` L237](https://github.com/kalonji-tools/purba/blob/e1490a30/CONTEXT.md?plain=1#L237) puts "the names a test imports" on purba's public surface.
- None of the eight part lines in [`LANDSCAPE.md` L57-L64](https://github.com/kalonji-tools/purba/blob/e1490a30/LANDSCAPE.md?plain=1#L57-L64) names them.
- [Each part is a crate, L68](https://github.com/kalonji-tools/purba/blob/e1490a30/docs/decisions/each-part-is-a-crate.md?plain=1#L68) binds no Python file. The design in depth that first moves a part to Python decides how the boundary of that part shows.
- Two records each give one name to a part. Fixtures builds each `use(…)`, as [a test names the fixture of each input, L41](https://github.com/kalonji-tools/purba/blob/e1490a30/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L41) says. Selection reads a decorator of purba by its text, as [a test carries only purba's own decorators, L41](https://github.com/kalonji-tools/purba/blob/e1490a30/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L41) says.
- [purba divides by responsibility and not by language, L55](https://github.com/kalonji-tools/purba/blob/e1490a30/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L55) puts built-in fixtures inside fixtures.
- Today the extension module adds one name, `_main`, in [`crates/purba/src/lib.rs` L154-L157](https://github.com/kalonji-tools/purba/blob/e1490a30/crates/purba/src/lib.rs#L154-L157). The crate `purba-fixtures` holds 10 lines and builds no input.
- [Carry the names that the map of strictness deferred into the map of purba's public surface](https://github.com/kalonji-tools/purba/issues/1063) waits for a map that no one has charted yet.

## Shapes raised so far

These were raised on 2026-11-20. No one has weighed them yet.

- **Each name lives in the part that runs it.** `use` goes to fixtures.
- **One part holds each name that a test imports.** The name raised for it was "interface". [`CONTEXT.md` L205](https://github.com/kalonji-tools/purba/blob/e1490a30/CONTEXT.md?plain=1#L205) and [each part is a crate, L39](https://github.com/kalonji-tools/purba/blob/e1490a30/docs/decisions/each-part-is-a-crate.md?plain=1#L39) already use "interface" for the `pub` items of a part.
- **Built-in fixtures go in a part apart from fixtures.** The name raised for it was "builtins". L55 above puts them inside fixtures.

## How it was found

A review of the crate spread on 2026-11-20, on `main` at `e1490a30`, after [#1116](https://github.com/kalonji-tools/purba/issues/1116) merged. The person asked if `fixtures` should give way to "interface", "builtins" or both.

Assisted-by: Claude:claude-opus-5-5
