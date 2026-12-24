//! The dial `[tool.purba.queries]`: the aliases of the project's file.

use purba_config::{Dial, kind};
pub use purba_query::Aliases;

/// `[tool.purba.queries]`: the aliases of the project's file.
pub static QUERIES: Dial<Aliases> = Dial::new("queries", read_aliases, Aliases::default);

/// The aliases that the value of `queries` declares, or the words of each
/// error of the value.
fn read_aliases(value: &toml::Value) -> Result<Aliases, Vec<String>> {
    let toml::Value::Table(table) = value else {
        return Err(vec![format!(
            "queries under [tool.purba] is {}; write a table, such as [tool.purba.queries]",
            kind(value)
        )]);
    };
    let mut errors = Vec::new();
    let mut declared = Vec::new();
    for (key, value) in table {
        match value {
            toml::Value::String(text) => declared.push((key.as_str(), text.as_str())),
            _ => errors.push(format!(
                "{key} under [tool.purba.queries] is {}; write a query in a string, \
                 such as fast = \"!path(tests/slow/**)\"",
                kind(value)
            )),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Aliases::new(declared, purba_errors::nearest)
}
