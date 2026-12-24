//! The asserts at the end of a body.

use ruff_python_ast::{Stmt, StmtAssert};

/// The asserts at the end of `body`, in source order.
///
/// The walk starts at the last statement of `body`, and goes up. It stops at
/// the first statement that is not an assert. When that statement is a `with`,
/// the walk goes on from the end of the `with`'s body. An `async with` stops
/// the walk.
#[must_use]
pub fn ending(body: &[Stmt]) -> Vec<&StmtAssert> {
    let mut segments: Vec<Vec<&StmtAssert>> = Vec::new();
    let mut current = body;
    loop {
        let mut asserts: Vec<&StmtAssert> = current
            .iter()
            .rev()
            .map_while(|statement| match statement {
                Stmt::Assert(assert) => Some(assert),
                _ => None,
            })
            .collect();
        asserts.reverse();
        let before = current.len() - asserts.len();
        segments.push(asserts);
        match before.checked_sub(1).map(|last| &current[last]) {
            Some(Stmt::With(with)) if !with.is_async => current = &with.body,
            _ => break,
        }
    }
    segments.into_iter().rev().flatten().collect()
}
