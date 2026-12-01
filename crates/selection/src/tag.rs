//! The tags of a test, which selection reads from its decorators, and the
//! table of the project's file that registers each tag with its meaning.

use std::collections::HashMap;
use std::fmt;

use purba_config::Dial;
use purba_kit::TAG;
use purba_parsing::{Facts, origins};
use ruff_python_ast::{Decorator, Expr, StmtFunctionDef};
use ruff_text_size::Ranged;

use crate::pattern::kind;

/// The tags that `[tool.purba.tags]` registers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tags(Vec<String>);

/// `[tool.purba.tags]`: each tag that a test may carry, with its meaning.
pub static TAGS: Dial<Tags> = Dial::new("tags", read, Tags::default);

/// The tags that the value of `tags` registers, or the words of each error of
/// the value.
fn read(value: &toml::Value) -> Result<Tags, Vec<String>> {
    let toml::Value::Table(table) = value else {
        return Err(vec![format!(
            "tags under [tool.purba] is {}; write a table, such as [tool.purba.tags]",
            kind(value)
        )]);
    };
    let mut errors = Vec::new();
    let mut tags = Vec::new();
    for (key, value) in table {
        if key.is_empty() || !key.chars().all(purba_query::is_tag) {
            errors.push(format!("{key} under [tool.purba.tags] is no tag"));
            continue;
        }
        match value {
            toml::Value::String(meaning) if !meaning.trim().is_empty() => tags.push(key.clone()),
            toml::Value::String(_) => errors.push(format!(
                "the tag \"{key}\" in [tool.purba.tags] has no meaning"
            )),
            _ => errors.push(format!(
                "{key} under [tool.purba.tags] is {}; write its meaning in a string, \
                 such as slow = \"takes over a second\"",
                kind(value)
            )),
        }
    }
    if errors.is_empty() {
        Ok(Tags(tags))
    } else {
        Err(errors)
    }
}

impl Tags {
    /// PROTOTYPE: each registered tag, in the order of the table.
    pub(crate) fn registered(&self) -> &[String] {
        &self.0
    }

    /// Whether the table holds `tag`.
    ///
    /// # Errors
    ///
    /// The tag, and the nearest registered tag, if any.
    pub(crate) fn hold(&self, tag: &str) -> Result<(), Unheld> {
        if self.0.iter().any(|held| held == tag) {
            return Ok(());
        }
        let names: Vec<&str> = self.0.iter().map(String::as_str).collect();
        Err(Unheld {
            tag: tag.to_owned(),
            nearest: purba_config::nearest(tag, &names).map(str::to_owned),
        })
    }
}

/// A tag that `[tool.purba.tags]` does not hold, and the nearest registered
/// tag, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unheld {
    tag: String,
    nearest: Option<String>,
}

impl fmt::Display for Unheld {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "[tool.purba.tags] holds no tag \"{}\"", self.tag)?;
        if let Some(nearest) = &self.nearest {
            write!(formatter, "; did you mean \"{nearest}\"?")?;
        }
        Ok(())
    }
}

/// What a decorator is to a tag.
pub enum Decorated<'d> {
    /// `@purba.tag(…)` or `@tag(…)`, through `root`, the name that the module
    /// imports from purba: the word of its tag, or the words of its refusal.
    Tag {
        root: &'d str,
        word: Result<String, String>,
    },
    /// `@tag(…)` or `@purba.tag(…)` in a file that does not import it: what
    /// the file does not import.
    Unimported(&'static str),
    /// Another decorator.
    Other,
}

/// What `decorator` is to a tag, by the names that the module's `imports`
/// bind. Only `@purba.tag` and `@tag`, through an import with no alias, are
/// purba's. `source` is the text of the module.
pub fn decorated<'d>(
    decorator: &'d Decorator,
    imports: &HashMap<&str, String>,
    source: &str,
) -> Decorated<'d> {
    let (callee, call) = match &decorator.expression {
        Expr::Call(call) => (&*call.func, Some(call)),
        other => (other, None),
    };
    let (root, origin) = match callee {
        Expr::Name(name) if name.id.as_str() == TAG => (name.id.as_str(), "purba.tag"),
        Expr::Attribute(attribute) if attribute.attr.as_str() == TAG => match &*attribute.value {
            Expr::Name(name) if name.id.as_str() == "purba" => (name.id.as_str(), "purba"),
            _ => return Decorated::Other,
        },
        _ => return Decorated::Other,
    };
    match imports.get(root) {
        None if root == TAG => return Decorated::Unimported("it from purba"),
        None => return Decorated::Unimported("purba"),
        Some(imported) if imported != origin => return Decorated::Other,
        Some(_) => {}
    }
    let written = &source[callee.range()];
    let read = match call {
        Some(call) => {
            if let ([Expr::StringLiteral(literal)], []) =
                (&*call.arguments.args, &*call.arguments.keywords)
            {
                return Decorated::Tag {
                    root,
                    word: Ok(literal.value.to_str().to_owned()),
                };
            }
            let arguments = &source[call.arguments.range()];
            let inside = arguments[1..arguments.len() - 1].trim();
            if inside.is_empty() {
                format!("@{written}()")
            } else {
                crate::on_one_line(inside)
            }
        }
        None => format!("@{written}"),
    };
    Decorated::Tag {
        root,
        word: Err(format!(
            "purba cannot read the tag {read}; a tag is one string, such as @{written}(\"slow\")"
        )),
    }
}

/// Each line that binds `name` again after the module's last import of it,
/// or under `global` in any function, in source order.
pub fn rebound(name: &str, facts: &Facts<'_>) -> Vec<usize> {
    let Some(imported) = facts
        .statements()
        .iter()
        .flat_map(|statement| origins(statement))
        .filter(|(bound, _)| bound.as_str().split('.').next() == Some(name))
        .map(|(bound, _)| bound.start())
        .max()
    else {
        return Vec::new();
    };
    let mut lines: Vec<usize> = facts
        .bindings()
        .get(name)
        .into_iter()
        .flatten()
        .filter(|binding| binding.in_function || binding.offset > imported)
        .map(|binding| facts.module().position(binding.offset).line())
        .collect();
    lines.sort_unstable();
    lines.dedup();
    lines
}

/// Each tag of `function`, in the order of its decorators.
pub fn tags_of(
    function: &StmtFunctionDef,
    imports: &HashMap<&str, String>,
    source: &str,
) -> Vec<String> {
    function
        .decorator_list
        .iter()
        .filter_map(|decorator| match decorated(decorator, imports, source) {
            Decorated::Tag { word: Ok(tag), .. } => Some(tag),
            _ => None,
        })
        .collect()
}

/// The words of each fault of `tags` on one test: a tag that `registered` does
/// not hold, and a tag that does not fit one before it, once each.
pub fn faults(tags: &[String], registered: &Tags) -> Vec<String> {
    let mut faults = Vec::new();
    for (at, tag) in tags.iter().enumerate() {
        match tags[..at]
            .iter()
            .filter(|before| !purba_kit::tags_fit(before, tag))
            .count()
        {
            0 => faults.extend(registered.hold(tag).err().map(|unheld| unheld.to_string())),
            1 => faults.push(format!("the tag \"{tag}\" stands twice on the test")),
            _ => {}
        }
    }
    faults
}
