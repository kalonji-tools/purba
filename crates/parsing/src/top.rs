//! The imports at the top of a module, above each other statement.

use ruff_python_ast::{Expr, Stmt};

use crate::Module;

/// The name of each module that `module` imports above its first other statement, in order
/// and once.
///
/// `docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md`
#[must_use]
pub fn top_imports(module: &Module) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (index, statement) in module.syntax().body.iter().enumerate() {
        let found: Vec<&str> = match statement {
            Stmt::Import(import) => import.names.iter().map(|alias| &*alias.name).collect(),
            Stmt::ImportFrom(import) if import.level == 0 => {
                import.module.iter().map(|name| &**name).collect()
            }
            Stmt::Expr(text) if index == 0 && matches!(*text.value, Expr::StringLiteral(_)) => {
                continue;
            }
            _ => break,
        };
        for name in found {
            if name != "__future__" && !names.iter().any(|known| known == name) {
                names.push(name.to_owned());
            }
        }
    }
    names
}
