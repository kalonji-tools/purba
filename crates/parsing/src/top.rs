//! The imports at the top of a module, above each other statement.

use ruff_python_ast::{Expr, Stmt};

use crate::Module;

/// The name of each module that `module` imports above its first other statement, in
/// order and once. A docstring and an import from `__future__` end nothing. A relative
/// import ends the list.
#[must_use]
pub fn top_imports(module: &Module) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (index, statement) in module.syntax().body.iter().enumerate() {
        let found: Vec<&str> = match statement {
            Stmt::Import(import) => import.names.iter().map(|alias| &*alias.name).collect(),
            Stmt::ImportFrom(import) => match &import.module {
                Some(name) if import.level == 0 => vec![&**name],
                _ => break,
            },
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
