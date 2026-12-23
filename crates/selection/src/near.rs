//! The check of a name near `test`.

use std::collections::HashSet;
use std::fmt;

use purba_config::FromRoot;
use purba_parsing::{Facts, is_test_name};
use ruff_python_ast::Stmt;
use ruff_text_size::{Ranged, TextSize};

/// A function whose name is near `test`, which is a project error.
///
/// Its name does not start with `test`, and its first word is
/// [`purba_errors::near`] `test`. Only selection constructs one. It displays its
/// kind and its words.
///
/// ```compile_fail,E0451
/// fn forge(path: purba_config::FromRoot) -> purba_selection::NameNear {
///     purba_selection::NameNear { path, name: "tset".into() }
/// }
/// ```
pub struct NameNear {
    path: FromRoot,
    name: String,
}

impl NameNear {
    /// The path of the function's module, from the root.
    #[must_use]
    pub const fn path(&self) -> &FromRoot {
        &self.path
    }

    /// The name of the function.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The project error of the function, in the words it displays.
    #[must_use]
    pub fn error(&self) -> purba_errors::Error {
        purba_errors::Error::project(self.to_string())
    }
}

impl fmt::Display for NameNear {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[name-near] {} is not a test, and its name is near the prefix test",
            self.name
        )
    }
}

/// Each name near `test` of the module at `path`, at its first `def`, in
/// source order. A `def` counts at the module's level, or in a block of a
/// statement there. A method and a `def` in a `def` do not count.
pub fn names_near(path: &FromRoot, facts: &Facts<'_>) -> Vec<(TextSize, NameNear)> {
    let mut seen: HashSet<&str> = HashSet::new();
    facts
        .statements()
        .iter()
        .filter_map(|statement| match statement {
            Stmt::FunctionDef(function) => Some(function),
            _ => None,
        })
        .filter(|function| is_near(&function.name) && seen.insert(function.name.as_str()))
        .map(|function| {
            (
                function.start(),
                NameNear {
                    path: path.clone(),
                    name: function.name.to_string(),
                },
            )
        })
        .collect()
}

/// Whether `name` is not the name of a test, and its first word, which ends
/// at its first `_`, is [`purba_errors::near`] `test` when case is ignored.
fn is_near(name: &str) -> bool {
    let word = name.split('_').next().unwrap_or_default();
    !is_test_name(name) && !purba_errors::near(&word.to_lowercase(), &["test"]).is_empty()
}
