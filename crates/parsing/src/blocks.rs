//! The blocks of a statement that hold other statements.

use std::iter;

use ruff_python_ast::{ExceptHandler, Stmt};

/// The blocks of `statement` that hold other statements, in source order. The
/// body of a `def` or a `class` is not one of them.
#[must_use]
pub fn blocks(statement: &Stmt) -> Vec<&[Stmt]> {
    holds(statement).map_or_else(Vec::new, |(_, blocks)| blocks)
}

/// The keyword of `statement` when it holds blocks: `if`, `try`, `with`, `for`,
/// `while` or `match`. An `async with` and an `async for` give `with` and
/// `for`.
#[must_use]
pub fn keyword(statement: &Stmt) -> Option<&'static str> {
    holds(statement).map(|(keyword, _)| keyword)
}

/// The keyword and the blocks of `statement`, when it holds blocks.
fn holds(statement: &Stmt) -> Option<(&'static str, Vec<&[Stmt]>)> {
    match statement {
        Stmt::If(branch) => Some((
            "if",
            iter::once(branch.body.as_slice())
                .chain(
                    branch
                        .elif_else_clauses
                        .iter()
                        .map(|clause| clause.body.as_slice()),
                )
                .collect(),
        )),
        Stmt::Try(attempt) => Some((
            "try",
            iter::once(attempt.body.as_slice())
                .chain(attempt.handlers.iter().map(|handler| {
                    let ExceptHandler::ExceptHandler(clause) = handler;
                    clause.body.as_slice()
                }))
                .chain([attempt.orelse.as_slice(), attempt.finalbody.as_slice()])
                .collect(),
        )),
        Stmt::With(with) => Some(("with", vec![with.body.as_slice()])),
        Stmt::For(each) => Some(("for", vec![each.body.as_slice(), each.orelse.as_slice()])),
        Stmt::While(each) => Some(("while", vec![each.body.as_slice(), each.orelse.as_slice()])),
        Stmt::Match(choice) => Some((
            "match",
            choice
                .cases
                .iter()
                .map(|case| case.body.as_slice())
                .collect(),
        )),
        _ => None,
    }
}
