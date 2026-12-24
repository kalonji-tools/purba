//! The dial `[tool.purba.platform]`: the query of each system.

use purba_config::{Dial, kind};

/// The keys of `[tool.purba.platform]`: each system whose query it may hold.
const SYSTEMS: [&str; 2] = ["linux", "macos"];

/// The query of each system that `[tool.purba.platform]` names, by its key.
#[derive(Debug, Clone, Default)]
pub struct Platform {
    pub(crate) queries: Vec<(&'static str, purba_query::Query)>,
}

/// `[tool.purba.platform]`: the query of each system, which leaves out each
/// test file that it does not name when that system runs the tests.
pub static PLATFORM: Dial<Platform> = Dial::new("platform", read_platform, Platform::default);

/// The query of each system that the value of `platform` holds, or the words
/// of each error of the value.
fn read_platform(value: &toml::Value) -> Result<Platform, Vec<String>> {
    let toml::Value::Table(table) = value else {
        return Err(vec![format!(
            "platform under [tool.purba] is {}; write a table, such as [tool.purba.platform]",
            kind(value)
        )]);
    };
    let mut errors = Vec::new();
    let mut queries = Vec::new();
    for (key, value) in table {
        let under = format!("{key} under [tool.purba.platform]");
        let Some(system) = SYSTEMS.into_iter().find(|system| system == key) else {
            let line = format!("{under} is no system");
            errors.push(
                match purba_errors::either(&purba_errors::near(key, &SYSTEMS)) {
                    Some(system) => format!("{line}; the nearest is {system}"),
                    None => line,
                },
            );
            continue;
        };
        let toml::Value::String(text) = value else {
            errors.push(format!(
                "{under} is {}; write a query in a string, \
                 such as linux = \"!path(tests/macos/**)\"",
                kind(value)
            ));
            continue;
        };
        match purba_query::parse(text) {
            Err(refusal) => errors.push(format!("{under} is no query: {refusal}")),
            Ok(tree) => {
                let mut picking = Vec::new();
                tests_inside_a_file(&tree, &mut picking);
                queries.push((system, tree));
                errors.extend(picking.into_iter().map(|term| {
                    format!("{under} holds {term}; a platform's query takes ids of files and path(")
                }));
            }
        }
    }
    if errors.is_empty() {
        Ok(Platform { queries })
    } else {
        Err(errors)
    }
}

/// Pushes onto `into` each term of `tree` that picks tests inside a file, as
/// the tester typed it: a name, a call, the id of a test, or a file of `@`,
/// whose query can name any test.
fn tests_inside_a_file(tree: &purba_query::Query, into: &mut Vec<String>) {
    match tree {
        purba_query::Query::Id(text) if text.contains("::") => into.push(text.clone()),
        purba_query::Query::Id(_) | purba_query::Query::Path(_) => {}
        purba_query::Query::Name(text) => into.push(format!("name({text})")),
        purba_query::Query::Tag(text) => into.push(format!("tag({text})")),
        purba_query::Query::Call { name, .. } => into.push(format!("{name}(")),
        purba_query::Query::At(path) => into.push(format!("@{path}")),
        purba_query::Query::Not(term) => tests_inside_a_file(term, into),
        purba_query::Query::And(terms) | purba_query::Query::Or(terms) => {
            for term in terms {
                tests_inside_a_file(term, into);
            }
        }
    }
}
