//! The setup that each test of `hand` shares.

use std::ops::ControlFlow;
use std::path::Path;

use purba_assertion::Rewrite;
use purba_config::FromRoot;
use purba_execution::{Handed, Module, Test};

/// A module, beside each test that `hand` runs in it.
pub type WithTests<T> = (Module, Vec<Test<T>>);

/// Hands `modules` to execution. The root is the empty path, so the path of
/// each module starts at the working folder, where the run starts too.
pub fn hand<T: Clone + std::fmt::Display, B>(
    modules: Vec<WithTests<T>>,
    each: impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    let folder = std::env::current_dir().expect("the test reads its working folder");
    purba_execution::hand(
        Path::new(""),
        &folder,
        Vec::new(),
        purba_execution::Dials {
            seed: 81,
            limit: purba_config::Seconds::new(60),
            cases: 1,
        },
        modules,
        each,
    )
    .map_continue(|_| ())
}

/// A test by the name of its function.
#[derive(Clone)]
pub struct Named(pub &'static str);

impl std::fmt::Display for Named {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

/// The test whose function is `name`, which carries nothing.
pub fn named(name: &'static str) -> Test<Named> {
    Test::new(Named(name), name)
}

/// The module at `name`, which hands on each test of `tests` by its name.
pub fn module(name: &str, source: &str, tests: &[&'static str]) -> WithTests<Named> {
    module_of(
        name,
        source,
        tests.iter().map(|&test| named(test)).collect(),
    )
}

/// The module at `name`, whose tests are the tests of `source`, beside
/// `tests`.
pub fn module_of<T>(name: &str, source: &str, tests: Vec<Test<T>>) -> WithTests<T> {
    (
        Module::new(
            FromRoot::under(Path::new(""), Path::new(name))
                .expect("each path starts at the empty path"),
            Rewrite::of_source(source, &tests_in(source)).expect("the source parses"),
        ),
        tests,
    )
}

/// The name of each `def test_…` at the top of `source`, as selection names
/// the tests of a module.
fn tests_in(source: &str) -> Vec<&str> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("def test_").map(|_| &line[4..]))
        .filter_map(|line| line.split_once('(').map(|(name, _)| name))
        .collect()
}
