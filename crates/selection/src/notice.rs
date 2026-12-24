//! The notice of each private name that a test reads.

use std::collections::HashSet;

use purba_parsing::{Arms, Enter, Module, Node, origins, walk};
use ruff_python_ast::{Expr, ExprContext, Stmt, StmtFunctionDef};
use ruff_text_size::{Ranged, TextSize};

use crate::{Lookup, Origin};

/// Whether `name` is private: it starts with `_`, and is not a dunder such as
/// `__len__`.
fn is_private(name: &str) -> bool {
    name.starts_with('_') && !(name.len() > 4 && name.starts_with("__") && name.ends_with("__"))
}

/// Whether a part of the dotted `path` is private.
fn of_a_private_path(path: &str) -> bool {
    path.split('.').any(is_private)
}

/// The notice of each line of the body of `function` that reads a private
/// name, in source order: `line N reads the private name X`, once for each
/// name of a line.
pub fn notices_of<'a>(
    function: &'a StmtFunctionDef,
    module: &Module,
    lookup: &Lookup<'a, '_>,
) -> Vec<String> {
    let line = |offset: TextSize| module.position(offset).line();
    let mut found = Names::of(&function.body, lookup);
    found.sort_by_key(|(offset, _)| *offset);
    let mut seen = HashSet::new();
    found
        .into_iter()
        .filter(|(offset, name)| seen.insert((line(*offset), name.clone())))
        .map(|(offset, name)| format!("line {} reads the private name {name}", line(offset)))
        .collect()
}

/// Each private name that a test's body reads, by its offset: an attribute, a
/// name that a private import at the module's level binds and the body does
/// not, and a private origin of an `import` in the body. The body of a nested
/// `def`, `lambda` or `class` is the test's too.
struct Names<'a, 'l> {
    lookup: &'l Lookup<'a, 'l>,
    found: Vec<(TextSize, String)>,
}

impl<'a> Names<'a, '_> {
    fn of(statements: &'a [Stmt], lookup: &Lookup<'a, '_>) -> Vec<(TextSize, String)> {
        let mut names = Names {
            lookup,
            found: Vec::new(),
        };
        walk(statements.iter().map(Node::Stmt), &mut names);
        names.found
    }
}

impl<'a> Arms<'a> for Names<'a, '_> {
    fn stmt(&mut self, statement: &'a Stmt) -> Enter {
        if let Stmt::Import(import) = statement {
            // In the body, `import a._b` names `a._b`, though it binds `a`.
            for alias in &import.names {
                if of_a_private_path(&alias.name) {
                    self.found.push((alias.start(), alias.name.to_string()));
                }
            }
        } else {
            for import in origins(statement) {
                if of_a_private_path(&import.origin) {
                    self.found.push((import.at, import.origin));
                }
            }
        }
        Enter::All
    }

    fn expr(&mut self, expr: &'a Expr) -> Enter {
        match expr {
            Expr::Attribute(attribute) if is_private(&attribute.attr) => {
                self.found
                    .push((attribute.attr.start(), attribute.attr.to_string()));
            }
            Expr::Name(name) if name.ctx == ExprContext::Load => {
                if let Origin::Imported(origin) = self.lookup.origin(name.id.as_str())
                    && of_a_private_path(origin)
                {
                    self.found.push((name.start(), origin.to_owned()));
                }
            }
            _ => {}
        }
        Enter::All
    }
}
