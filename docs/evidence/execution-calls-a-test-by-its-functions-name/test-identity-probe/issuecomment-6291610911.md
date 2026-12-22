## Probe: execution and reporting never name the identity's type

A throwaway workspace of five crates, with only the arrows that the parts diagram draws among them. It stands in for parsing and assertion, and it calls no Python. It does not hold the `Worker` of execution.

<details><summary>The five <code>lib.rs</code> files</summary>

`selection/src/lib.rs`

```rust
use std::fmt;
/// A test's identity. Its fields are private, so only this crate constructs one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestId { path: String, function: String }
impl TestId {
    pub fn function(&self) -> &str { &self.function }
    pub fn path(&self) -> &str { &self.path }
}
impl fmt::Display for TestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}::{}", self.path, self.function) }
}
/// Stands in for reading the AST: names each test function of the module at `path`.
pub fn select(path: &str, functions: &[&str]) -> Vec<TestId> {
    functions.iter().map(|f| TestId { path: path.to_owned(), function: (*f).to_owned() }).collect()
}
```

`execution/src/lib.rs`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Passed, Failed, Unknown }
/// Calls `function` in the loaded module. It names no test: it holds a function name.
pub fn run(module_path: &str, function: &str) -> Outcome {
    let _ = module_path;
    match function { "test_one" => Outcome::Passed, "test_two" => Outcome::Failed, _ => Outcome::Unknown }
}
```

`dispatch/src/lib.rs`

```rust
use purba_execution::{run, Outcome};
use purba_selection::TestId;
/// Hands each test to execution, and returns each outcome beside its test.
pub fn dispatch(tests: Vec<TestId>) -> Vec<(TestId, Outcome)> {
    tests.into_iter().map(|id| { let o = run(id.path(), id.function()); (id, o) }).collect()
}
```

`reporting/src/lib.rs`

```rust
use std::fmt::Display;
use purba_execution::Outcome;
/// Renders one line for each test. It never formats a name: the identity's Display does.
pub fn render<T: Display>(results: &[(T, Outcome)]) -> String {
    results.iter().map(|(id, o)| format!("{id} {}\n", match o { Outcome::Passed => "passed", Outcome::Failed => "failed", Outcome::Unknown => "unknown" })).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_line_starts_with_the_identity() {
        assert_eq!(render(&[("x::t", Outcome::Passed)]), "x::t passed\n", "a line is the identity, a space, then the outcome");
    }
}
```

`command/src/lib.rs`

```rust
pub fn run(path: &str) -> String {
    let tests = purba_selection::select(path, &["test_one", "test_two", "test_three"]);
    purba_reporting::render(&purba_dispatch::dispatch(tests))
}
#[cfg(test)]
mod tests {
    #[test]
    fn three_lines() {
        assert_eq!(super::run("tests/test_a.py"), "tests/test_a.py::test_one passed\ntests/test_a.py::test_two failed\ntests/test_a.py::test_three unknown\n", "each line holds the path as typed");
    }
}
```

</details>

Each manifest names only these arrows: dispatch uses selection and execution, reporting uses execution, and command uses selection, dispatch and reporting.

Output, with the empty test binaries left out:

```
cargo 1.101.0-nightly (3960fa69b 2026-10-12)
rustc 1.101.0-nightly (b6eeb93c9 2026-10-18)
$ cargo test
test tests::three_lines ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test tests::a_line_starts_with_the_identity ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
$ cargo metadata (purba-* edges)
purba-command -> purba-dispatch
purba-command -> purba-reporting
purba-command -> purba-selection
purba-dispatch -> purba-execution
purba-dispatch -> purba-selection
purba-reporting -> purba-execution
$ red 1: command builds a TestId itself
error[E0451]: fields `path` and `function` of struct `TestId` are private
error: could not compile `purba-command` (lib) due to 1 previous error
$ red 2: reporting names purba_selection::TestId
error[E0433]: cannot find module or crate `purba_selection` in this scope
error: could not compile `purba-reporting` (lib) due to 1 previous error
```

| what | result |
|---|---|
| command runs the three tests through dispatch and reporting | each line starts with `tests/test_a.py::` and the function's name |
| reporting's own test, with a `&str` in place of the identity | passes, with no selection in its manifest |
| command builds a `TestId` itself | `E0451`, because its fields are private |
| reporting names `purba_selection::TestId` | `E0433`, because its manifest does not name selection |

Each red control was reverted, and the workspace builds again.

Assisted-by: Claude:claude-opus-5-5
