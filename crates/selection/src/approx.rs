//! The piece `approx`, which compares a computed float within a tolerance, and
//! a gap or a rounding that a test checks by hand in its place.

use purba_parsing::{Check, Lookup, Module, inputs_of, is_literal};
use ruff_python_ast::{CmpOp, Expr, ExprCall, Number, Operator, UnaryOp};
use ruff_text_size::{Ranged, TextSize};

use crate::rules::no_literal;
use crate::{Reason, on_one_line, strict_check};

/// Where a part of an expected value stands.
#[derive(Clone, Copy)]
enum Place {
    Value,
    Set,
    Key,
}

/// Each `approx` of purba that `side` holds alone or as an item, in source
/// order, and where it stands. It looks into none.
fn calls<'a>(side: &'a Expr, lookup: &Lookup<'_, '_>) -> Vec<(&'a Expr, &'a ExprCall, Place)> {
    let mut found = Vec::new();
    let mut pending = vec![(side, Place::Value)];
    while let Some((part, place)) = pending.pop() {
        // An item of a tuple in a set stands in that set.
        let below = |inner| match place {
            Place::Value => inner,
            Place::Set | Place::Key => place,
        };
        match part {
            Expr::Call(call) if lookup.is_approx(call) => found.push((part, call, place)),
            Expr::List(list) => pending.extend(list.elts.iter().map(|item| (item, place))),
            Expr::Tuple(tuple) => pending.extend(tuple.elts.iter().map(|item| (item, place))),
            Expr::Set(set) => {
                pending.extend(set.elts.iter().map(|item| (item, below(Place::Set))));
            }
            Expr::Dict(dict) => {
                for item in &dict.items {
                    pending.extend(item.key.iter().map(|key| (key, below(Place::Key))));
                    pending.push((&item.value, place));
                }
            }
            _ => {}
        }
    }
    found.sort_by_key(|(part, ..)| part.start());
    found
}

/// The number that `expr` writes, and whether its signs make it negative.
fn signed(mut expr: &Expr) -> Option<(&Number, bool)> {
    let mut negative = false;
    loop {
        match expr {
            Expr::UnaryOp(unary) if matches!(unary.op, UnaryOp::UAdd | UnaryOp::USub) => {
                negative ^= unary.op == UnaryOp::USub;
                expr = &unary.operand;
            }
            Expr::NumberLiteral(number) => return Some((&number.value, negative)),
            _ => return None,
        }
    }
}

/// Whether `number` is 0.
fn is_zero(number: &Number) -> bool {
    match number {
        Number::Int(int) => int.as_u64() == Some(0),
        Number::Float(float) => *float == 0.0,
        Number::Complex { real, imag } => *real == 0.0 && *imag == 0.0,
    }
}

/// What `value` is, when it is a literal that is no number.
const fn no_number(value: &Expr) -> Option<&'static str> {
    Some(match value {
        Expr::List(_) => "a list",
        Expr::Tuple(_) => "a tuple",
        Expr::Dict(_) => "a dict",
        Expr::Set(_) => "a set",
        Expr::StringLiteral(_) | Expr::FString(_) => "a str",
        Expr::BytesLiteral(_) => "bytes",
        Expr::BooleanLiteral(_) => "a bool",
        Expr::NoneLiteral(_) => "None",
        Expr::EllipsisLiteral(_) => "an ellipsis",
        _ => return None,
    })
}

/// The words of the fault of `value`, the tolerance that `name` gives. It reads
/// the class and the sign of a literal, and computes nothing.
fn of_tolerance(name: &str, value: &Expr, source: &str) -> Option<String> {
    let number = signed(value);
    let class = match number {
        Some((Number::Complex { .. }, _)) => Some("a complex"),
        _ => no_number(value),
    };
    if let Some(class) = class {
        return Some(format!(
            "takes {class} as {name}=, and a tolerance is an int or a float"
        ));
    }
    number
        .is_some_and(|(number, negative)| negative && !is_zero(number))
        .then(|| {
            let value = on_one_line(&source[value.range()]);
            format!("takes {name}={value}, and a tolerance is 0 or more")
        })
}

/// The words of each fault of what `call`, a call of purba's `approx`, takes.
fn of_arguments(call: &ExprCall, source: &str) -> Vec<String> {
    let [value] = &*call.arguments.args else {
        let count = call.arguments.args.len();
        return vec![format!(
            "takes {count} values by position, and an approx takes one"
        )];
    };
    let mut faults: Vec<String> = no_number(value)
        .map(|what| format!("takes {what}, and an approx takes one number"))
        .into_iter()
        .collect();
    let mut tolerances = Vec::new();
    for keyword in &call.arguments.keywords {
        match keyword.arg.as_deref() {
            Some(name @ ("abs" | "rel")) => {
                tolerances.push(name);
                faults.extend(of_tolerance(name, &keyword.value, source));
            }
            Some(name) => faults.push(format!(
                "takes {name}=, and an approx takes one tolerance, abs= or rel="
            )),
            None => faults
                .push("unpacks its tolerance, and an approx names it, abs= or rel=".to_owned()),
        }
    }
    let zero = signed(value).is_some_and(|(number, _)| is_zero(number));
    let count = match &*tolerances {
        [] if call.arguments.keywords.is_empty() => {
            "takes no tolerance, and an approx takes one, abs= or rel="
        }
        ["rel"] if zero => "takes rel= for a 0, and only 0 is within a share of 0: give it abs=",
        [_, _] => "takes two tolerances, and an approx takes one, abs= or rel=",
        _ => return faults,
    };
    faults.push(count.to_owned());
    faults
}

/// Each fault of each `approx` of purba that `side`, an expected value, holds.
pub fn of_value(side: &Expr, lookup: &Lookup<'_, '_>, module: &Module) -> Vec<Reason> {
    calls(side, lookup)
        .into_iter()
        .flat_map(|(_, call, place)| {
            let at = module.position(call.start()).line();
            let words = match place {
                Place::Value => of_arguments(call, module.source()),
                Place::Set => {
                    vec!["sits in a set, and a set finds an item by its exact value".to_owned()]
                }
                Place::Key => {
                    vec!["is a key of a dict, and a dict finds a key by its exact value".to_owned()]
                }
            };
            words.into_iter().map(move |words| {
                let words = format!("the approx at line {at} {words}");
                Reason::Approx(&strict_check::PIECE_ARGUMENTS, words)
            })
        })
        .collect()
}

/// Each fault of `check`, a comparison whose assert starts at `start`: an
/// `approx` of purba beside an operator other than `==`, each fault of each such
/// `approx`, one on the side of the reading that takes no literal, and a gap or
/// a rounding that the test checks by hand.
pub fn faults(
    check: Check<'_>,
    start: TextSize,
    lookup: &Lookup<'_, '_>,
    module: &Module,
) -> Vec<(TextSize, Reason)> {
    let (at, source) = (module.position(start).line(), module.source());
    let Check::Compare {
        op,
        left,
        right,
        expected,
    } = check
    else {
        return Vec::new();
    };
    let sides = [left, right];
    let holds_purbas = |side| !calls(side, lookup).is_empty();
    let mut faults = Vec::new();
    if op != CmpOp::Eq && sides.into_iter().any(holds_purbas) {
        let words = format!(
            "line {at} compares to an approx by {}, and only == takes an approx",
            op.as_str()
        );
        faults.push(Reason::Approx(&strict_check::PIECE_ARGUMENTS, words));
    }
    for side in sides {
        faults.extend(of_value(side, lookup, module));
        if !std::ptr::eq(side, expected.of(left, right)) {
            let is_approx = |call: &_| lookup.is_approx(call);
            faults.extend(
                calls(side, lookup)
                    .into_iter()
                    .filter(|(part, ..)| inputs_of(part, |_| false, is_approx).is_none())
                    .map(|(part, ..)| Reason::NoLiteral(at, no_literal(part, source))),
            );
        }
    }
    faults.extend(by_hand(op, left, right, lookup, source).map(|words| {
        Reason::Approx(
            &strict_check::TOLERANCE_BY_HAND,
            format!("line {at} {words}"),
        )
    }));
    faults.into_iter().map(|fault| (start, fault)).collect()
}

/// The values by position of `expr`, when it calls one of `names` by position
/// alone.
fn called<'a>(expr: &'a Expr, names: &[&str], lookup: &Lookup<'_, '_>) -> &'a [Expr] {
    match expr {
        Expr::Call(call)
            if call.arguments.keywords.is_empty()
                && !call.arguments.args.iter().any(Expr::is_starred_expr)
                && lookup
                    .qualified(&call.func)
                    .is_some_and(|name| names.contains(&name.as_str())) =>
        {
            &call.arguments.args
        }
        _ => &[],
    }
}

/// The words of a gap or a rounding that a comparison checks by hand, with the
/// `approx` that takes its place.
fn by_hand(
    op: CmpOp,
    left: &Expr,
    right: &Expr,
    lookup: &Lookup<'_, '_>,
    source: &str,
) -> Option<String> {
    let text = |expr: &Expr| on_one_line(&source[expr.range()]);
    // What `approx` takes as its number.
    let is_plain = |expr: &Expr| is_literal(expr) && no_number(expr).is_none();
    let write = |reading: &Expr, expected: &Expr, tolerance: &str| {
        let reading = match reading {
            // Each binds no tighter than `==`.
            Expr::BoolOp(_) | Expr::Compare(_) | Expr::If(_) | Expr::Lambda(_) | Expr::Named(_) => {
                format!("({})", text(reading))
            }
            Expr::UnaryOp(unary) if unary.op == UnaryOp::Not => format!("({})", text(reading)),
            _ => text(reading),
        };
        format!(
            "write {reading} == approx({}, abs={tolerance})",
            text(expected)
        )
    };
    let (gap, limit) = match op {
        CmpOp::Lt | CmpOp::LtE => (left, right),
        CmpOp::Gt | CmpOp::GtE => (right, left),
        CmpOp::Eq => {
            return [(left, right), (right, left)]
                .into_iter()
                .find_map(|(rounded, expected)| {
                    let [reading, Expr::NumberLiteral(places)] =
                        called(rounded, &["builtins.round"], lookup)
                    else {
                        return None;
                    };
                    let Number::Int(places) = &places.value else {
                        return None;
                    };
                    let half = half_of_place(places.as_u64()?);
                    is_plain(expected)
                        .then(|| format!("rounds its reading: {}", write(reading, expected, &half)))
                });
        }
        _ => return None,
    };
    let [Expr::BinOp(minus)] = called(gap, &["builtins.abs", "math.fabs"], lookup) else {
        return None;
    };
    let is_tolerance = is_literal(limit) && of_tolerance("abs", limit, source).is_none();
    if minus.op != Operator::Sub || !is_tolerance {
        return None;
    }
    // The gap of two readings has no literal to write.
    let (reading, expected) = match (is_plain(&minus.left), is_plain(&minus.right)) {
        (false, true) => (&*minus.left, &*minus.right),
        (true, false) => (&*minus.right, &*minus.left),
        _ => return None,
    };
    Some(format!(
        "checks a gap and hides the reading: {}",
        write(reading, expected, &text(limit))
    ))
}

/// Half of the last place that a rounding to `places` keeps, as Python writes
/// it: `0.005` for 2, and `5e-10` for 9.
fn half_of_place(places: u64) -> String {
    match places {
        0 => "0.5".to_owned(),
        1 => "0.05".to_owned(),
        2 => "0.005".to_owned(),
        3 => "0.0005".to_owned(),
        _ => format!("5e-{:02}", places.saturating_add(1)),
    }
}
