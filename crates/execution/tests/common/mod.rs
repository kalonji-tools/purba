//! The setup that each test of execution shares.

use std::path::Path;

use purba_assertion::Rewrite;
use purba_config::FromRoot;
use purba_execution::{Module, Purba};

/// Gives `work` purba's process. The root is the empty path, so the path of
/// each module starts at the working folder, where the run starts too.
#[expect(
    clippy::disallowed_methods,
    reason = "a test of execution runs each step that hand runs"
)]
pub fn attach<R>(work: impl for<'py> FnOnce(&Purba<'py>) -> R) -> R {
    let folder = std::env::current_dir().expect("the test reads its working folder");
    purba_execution::attach(Path::new(""), &folder, work)
}

/// The module at `name`, whose tests are the tests of `source`.
pub fn module(name: &str, source: &str) -> Module {
    Module::new(
        FromRoot::under(Path::new(""), Path::new(name))
            .expect("each path starts at the empty path"),
        Rewrite::of_source(source, &tests_in(source)).expect("the source parses"),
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
