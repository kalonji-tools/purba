//! Each `except` of a test that only passes.

use purba_parsing::TestFacts;
use ruff_python_ast::{ExceptHandler, Expr, Stmt};
use ruff_text_size::{Ranged, TextSize};

use crate::on_one_line;

/// Each `except` of each `try` of a test, as `own` holds them, whose body only
/// passes, by its offset, with its type as `source` writes it, or `None` for a
/// bare `except:`, and whether it is an `except*`. A tuple gains the
/// parentheses that `as` needs after it.
pub fn passing_excepts(own: &TestFacts<'_>, source: &str) -> Vec<(TextSize, Option<String>, bool)> {
    let mut found = Vec::new();
    for attempt in own.tries() {
        for handler in &attempt.handlers {
            let ExceptHandler::ExceptHandler(clause) = handler;
            if only_passes(&clause.body) {
                let kind = clause.type_.as_deref().map(|kind| {
                    let text = on_one_line(&source[kind.range()]);
                    match kind {
                        Expr::Tuple(tuple) if !tuple.parenthesized => format!("({text})"),
                        _ => text,
                    }
                });
                found.push((clause.start(), kind, attempt.is_star));
            }
        }
    }
    found
}

/// Whether each statement of `body` is `pass`, `...` or a string.
fn only_passes(body: &[Stmt]) -> bool {
    body.iter().all(|statement| match statement {
        Stmt::Pass(_) => true,
        Stmt::Expr(expression) => matches!(
            &*expression.value,
            Expr::EllipsisLiteral(_) | Expr::StringLiteral(_)
        ),
        _ => false,
    })
}
