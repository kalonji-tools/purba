//! The literals and the inputs of an expression.

use ruff_python_ast::{Expr, ExprCall, Operator};
use ruff_text_size::{Ranged, TextSize};

/// Whether `expr` is a literal.
///
/// A literal is a string, bytes, a number, `True`, `False`, `None`, `...`, an
/// f-string with no placeholder, an operator on literals, or a list, tuple, set
/// or dict of these, where a dict may spread one with `**`.
#[must_use]
pub fn is_literal(expr: &Expr) -> bool {
    inputs_of(expr, |_| false, |_| false).is_some()
}

/// The inputs of `expr`, when it is a literal once each input counts as one.
///
/// An input is a name that `is_input` takes. It stands alone, or as an item, a
/// key or a value of a list, a tuple, a set or a dict at any depth, or after
/// `**` in a dict. A name that an operator takes, or that follows `*`, makes no
/// literal. A call that `is_approx` takes counts as a literal where a name may
/// stand and each of its values is a literal. Each input comes once, in source
/// order. `None` when `expr` is no such literal.
#[must_use]
pub fn inputs_of(
    expr: &Expr,
    is_input: impl Fn(&str) -> bool,
    is_approx: impl Fn(&ExprCall) -> bool,
) -> Option<Vec<&str>> {
    // A walk that recurses once for each level of nesting overflows the stack
    // on an expression that nests deeper than the stack. Each pending value
    // carries whether an operator takes it.
    let mut pending = vec![(expr, false)];
    let mut inputs: Vec<(TextSize, &str)> = Vec::new();
    while let Some((expr, operand)) = pending.pop() {
        match expr {
            Expr::StringLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_) => {}
            Expr::FString(string)
                if string
                    .value
                    .f_strings()
                    .all(|part| part.elements.interpolations().next().is_none()) => {}
            Expr::Name(name) if !operand && is_input(name.id.as_str()) => {
                inputs.push((name.start(), name.id.as_str()));
            }
            Expr::Call(call) if !operand && is_approx(call) => {
                pending.extend(call.arguments.args.iter().map(|value| (value, true)));
                pending.extend(
                    call.arguments
                        .keywords
                        .iter()
                        .map(|keyword| (&keyword.value, true)),
                );
            }
            Expr::UnaryOp(operation) => pending.push((&operation.operand, true)),
            Expr::BinOp(operation) => {
                pending.push((&operation.left, true));
                pending.push((&operation.right, true));
            }
            Expr::List(list) => pending.extend(list.elts.iter().map(|item| (item, operand))),
            Expr::Tuple(tuple) => pending.extend(tuple.elts.iter().map(|item| (item, operand))),
            Expr::Set(set) => pending.extend(set.elts.iter().map(|item| (item, operand))),
            Expr::Dict(dict) => {
                for item in &dict.items {
                    if let Some(key) = &item.key {
                        pending.push((key, operand));
                    }
                    pending.push((&item.value, operand));
                }
            }
            _ => return None,
        }
    }
    inputs.sort_by_key(|(start, _)| *start);
    let mut names: Vec<&str> = Vec::new();
    for (_, name) in inputs {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Some(names)
}

/// The inputs of `kind`, the type of an `isinstance`, when it is a class by
/// its name.
///
/// A class by its name is a name or a dotted name whose head is neither an
/// input nor a name that `is_bound` takes, or an input that `is_input` takes,
/// standing alone, or a tuple or a `|` of these, where `None` may stand in a
/// `|`. A tuple or a `|` inside a tuple, and a tuple inside a `|`, is none.
/// Each input comes once, in source order.
///
/// # Errors
///
/// The first part of `kind`, in source order, that is no class by its name.
pub fn class_inputs(
    kind: &Expr,
    is_input: impl Fn(&str) -> bool,
    is_bound: impl Fn(&str) -> bool,
) -> Result<Vec<&str>, &Expr> {
    /// Where a part of the type stands.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Place {
        Whole,
        Tuple,
        Union,
    }
    let mut names: Vec<&str> = Vec::new();
    // Each part still to judge, last first, and where it stands.
    let mut pending = vec![(kind, Place::Whole)];
    while let Some((part, place)) = pending.pop() {
        match part {
            Expr::Tuple(tuple) if place == Place::Whole && !tuple.elts.is_empty() => {
                pending.extend(tuple.elts.iter().rev().map(|item| (item, Place::Tuple)));
            }
            Expr::BinOp(operation) if place != Place::Tuple && operation.op == Operator::BitOr => {
                pending.push((&operation.right, Place::Union));
                pending.push((&operation.left, Place::Union));
            }
            Expr::NoneLiteral(_) if place == Place::Union => {}
            Expr::Name(name) if is_input(name.id.as_str()) => {
                if !names.contains(&name.id.as_str()) {
                    names.push(name.id.as_str());
                }
            }
            _ => match head(part) {
                Some(head) if !is_input(head) && !is_bound(head) => {}
                _ => return Err(part),
            },
        }
    }
    Ok(names)
}

/// Whether `expr` is a name or a dotted name.
#[must_use]
pub fn is_dotted_name(expr: &Expr) -> bool {
    head(expr).is_some()
}

/// The first name of `expr`, when it is a name or a dotted name.
fn head(mut expr: &Expr) -> Option<&str> {
    loop {
        match expr {
            Expr::Name(name) => return Some(name.id.as_str()),
            Expr::Attribute(attribute) => expr = &attribute.value,
            _ => return None,
        }
    }
}
