//! The pieces of the kit that a test carries on its `def`: `@purba.skip_if(…)`,
//! and `@skip_if(…)` after `from purba import skip_if`.

use std::collections::HashMap;

use purba_kit::SKIP_IF;
use purba_parsing::{Facts, origins};
use ruff_python_ast::{Decorator, Expr, UnaryOp};
use ruff_text_size::Ranged;

/// The name of the module that a test imports the kit from.
const PURBA: &str = "purba";

/// A piece that `decorator` names: the name that the module imports from
/// purba, through which the decorator reaches it, and the words of its fault,
/// if any. `None` for a decorator that is not purba's, such as one through an
/// alias, or one that the module does not import from purba.
pub fn of<'d>(
    decorator: &'d Decorator,
    imports: &HashMap<&str, String>,
) -> Option<(&'d str, Option<&'static str>)> {
    let (callee, call) = match &decorator.expression {
        Expr::Call(call) => (&*call.func, Some(call)),
        other => (other, None),
    };
    let (root, origin) = match callee {
        Expr::Name(name) if name.id.as_str() == SKIP_IF => (name.id.as_str(), "purba.skip_if"),
        Expr::Attribute(attribute) if attribute.attr.as_str() == SKIP_IF => {
            match &*attribute.value {
                Expr::Name(name) if name.id.as_str() == PURBA => (name.id.as_str(), PURBA),
                _ => return None,
            }
        }
        _ => return None,
    };
    if imports.get(root).map(String::as_str) != Some(origin) {
        return None;
    }
    let literal = call
        .and_then(|call| call.arguments.args.first())
        .is_some_and(is_literal);
    Some((
        root,
        literal.then_some("the condition of skip_if is a literal"),
    ))
}

/// Whether `expr` is a constant of Python's grammar, with or without a sign.
fn is_literal(expr: &Expr) -> bool {
    match expr {
        Expr::UnaryOp(unary) if matches!(unary.op, UnaryOp::UAdd | UnaryOp::USub) => {
            is_literal(&unary.operand)
        }
        other => other.is_literal_expr(),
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
