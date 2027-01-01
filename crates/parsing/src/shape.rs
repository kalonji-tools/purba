//! The shape of an assert: the check that its test makes.

use ruff_python_ast::{CmpOp, Expr, ExprCall, UnaryOp};

use crate::literal::inputs_of;
use crate::{Arms, Enter, Node, walk};

/// One of the four reads that an expectation may take besides a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reads {
    /// `not x`: the reading is empty or false.
    Not,
    /// `isinstance(x, T)`: the reading is an instance of `T`.
    Instance,
    /// `x.startswith(y)`: the reading starts with `y`.
    Start,
    /// `x.endswith(y)`: the reading ends with `y`.
    End,
}

/// One side of a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// This side of a comparison of `left` and `right`.
    #[must_use]
    pub const fn of<'a>(self, left: &'a Expr, right: &'a Expr) -> &'a Expr {
        match self {
            Self::Left => left,
            Self::Right => right,
        }
    }
}

/// One check: a comparison of two values by one operator, or one of the four
/// reads.
#[derive(Clone, Copy, Debug)]
pub enum Check<'a> {
    /// `left <op> right`, and the side that is its expected value: the side
    /// that is a literal, the right side when both are. When neither is, the
    /// side that holds only literals and inputs, the right side when both do
    /// or when neither does.
    Compare {
        op: CmpOp,
        left: &'a Expr,
        right: &'a Expr,
        expected: Side,
    },
    /// One of the four reads: its reading, and the type or the argument that
    /// it takes. `not x` takes none.
    Read {
        read: Reads,
        reading: &'a Expr,
        other: Option<&'a Expr>,
    },
}

impl<'a> Check<'a> {
    /// The values of this check, in source order. A comparison gives both
    /// sides. A read gives its reading, and the type or the argument that it
    /// takes.
    #[must_use]
    pub const fn values(self) -> (&'a Expr, Option<&'a Expr>) {
        match self {
            Self::Compare { left, right, .. } => (left, Some(right)),
            Self::Read { reading, other, .. } => (reading, other),
        }
    }
}

/// The shape of an assert's test.
#[derive(Clone, Copy, Debug)]
pub enum Shape<'a> {
    /// The test is one check.
    Check(Check<'a>),
    /// `all(<check> for <target> in <reading>)`, or `any(…)`: a generator with
    /// one `for` and no `if`, whose item is one check.
    Each {
        any: bool,
        check: Check<'a>,
        item: &'a Expr,
        target: &'a Expr,
        reading: &'a Expr,
    },
    /// Another `all()` or `any()`: its function, and the words that name its
    /// shape, such as `with an if`.
    OtherEach {
        function: &'static str,
        shape: &'static str,
    },
    /// Any other test. It is no check.
    Other,
}

/// The shape of `test`.
///
/// A comparison is one check when it has one operator. A read is one check
/// when it is `not x`, `isinstance(x, T)` with two positional arguments, or
/// `x.startswith(y)` or `x.endswith(y)` with one.
///
/// An `all()` or an `any()` is `Each` or `OtherEach` only when it takes one
/// positional argument, a generator or a list. An `if`, a second `for` or a `:=` in the
/// item names its shape first. An `all()` or an `any()` of another argument,
/// or of a generator whose one `for` is async or whose item is no check, is
/// `Other`.
///
/// An input is a name that `is_input` takes, as [`inputs_of`] counts it. The
/// inputs decide the expected side of a comparison where neither side is a
/// literal. A call of purba's `approx` is one that `is_approx` takes, and it
/// counts as a literal there.
#[must_use]
pub fn shape(
    test: &Expr,
    is_input: impl Fn(&str) -> bool,
    is_approx: impl Fn(&ExprCall) -> bool,
) -> Shape<'_> {
    let expected = |left: &Expr, right: &Expr| expected(left, right, &is_input, &is_approx);
    if let Some(check) = check(test, &expected) {
        return Shape::Check(check);
    }
    each(test, &expected).unwrap_or(Shape::Other)
}

/// The check that `test` is, or `None`. `expected` gives the expected side of a
/// comparison of two values.
fn check<'a>(test: &'a Expr, expected: &impl Fn(&Expr, &Expr) -> Side) -> Option<Check<'a>> {
    match test {
        Expr::Compare(compare) => match (&*compare.ops, &*compare.operands) {
            ([op], [left, right]) => Some(Check::Compare {
                op: *op,
                left,
                right,
                expected: expected(left, right),
            }),
            _ => None,
        },
        _ => read(test).map(|(read, reading, other)| Check::Read {
            read,
            reading,
            other,
        }),
    }
}

/// The expected side of a comparison of `left` and `right`, as
/// [`Check::Compare`] says, where `is_input` takes each input, and `is_approx`
/// each call of purba's `approx`.
fn expected(
    left: &Expr,
    right: &Expr,
    is_input: impl Fn(&str) -> bool,
    is_approx: impl Fn(&ExprCall) -> bool,
) -> Side {
    let is_literal = |side| inputs_of(side, |_| false, &is_approx).is_some();
    let holds = |side| inputs_of(side, &is_input, &is_approx).is_some();
    if !is_literal(right) && (is_literal(left) || !holds(right) && holds(left)) {
        Side::Left
    } else {
        Side::Right
    }
}

/// The read of `test`, its reading, and the type or the argument that it
/// takes, or `None`.
fn read(test: &Expr) -> Option<(Reads, &Expr, Option<&Expr>)> {
    match test {
        Expr::UnaryOp(operation) if operation.op == UnaryOp::Not => {
            Some((Reads::Not, &operation.operand, None))
        }
        Expr::Call(call) if call.arguments.keywords.is_empty() => {
            let arguments = &*call.arguments.args;
            if arguments.iter().any(Expr::is_starred_expr) {
                return None;
            }
            match (&*call.func, arguments) {
                (Expr::Name(name), [reading, kind]) if name.id.as_str() == "isinstance" => {
                    Some((Reads::Instance, reading, Some(kind)))
                }
                (Expr::Attribute(attribute), [argument]) => match attribute.attr.as_str() {
                    "startswith" => Some((Reads::Start, &attribute.value, Some(argument))),
                    "endswith" => Some((Reads::End, &attribute.value, Some(argument))),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether `is` takes `expr`, or an expression in it at any depth.
fn holds(expr: &Expr, is: fn(&Expr) -> bool) -> bool {
    struct Holds(fn(&Expr) -> bool, bool);
    impl<'a> Arms<'a> for Holds {
        fn expr(&mut self, expr: &'a Expr) -> Enter {
            self.1 |= self.0(expr);
            if self.1 { Enter::Nothing } else { Enter::All }
        }
    }
    let mut holds = Holds(is, false);
    walk([Node::Expr(expr)], &mut holds);
    holds.1
}

/// The `all()` or the `any()` that `test` is, as `shape` gives it, or `None`.
fn each<'a>(test: &'a Expr, expected: &impl Fn(&Expr, &Expr) -> Side) -> Option<Shape<'a>> {
    let Expr::Call(call) = test else {
        return None;
    };
    let (Expr::Name(name), [argument], []) = (
        &*call.func,
        &*call.arguments.args,
        &*call.arguments.keywords,
    ) else {
        return None;
    };
    let (function, any) = match name.id.as_str() {
        "all" => ("all", false),
        "any" => ("any", true),
        _ => return None,
    };
    let other = |shape| Some(Shape::OtherEach { function, shape });
    let generator = match argument {
        Expr::Generator(generator) => generator,
        Expr::ListComp(_) => return other("of a list, not a generator"),
        _ => return None,
    };
    match &*generator.generators {
        [one] if !one.ifs.is_empty() => other("with an if"),
        [_] if holds(&generator.elt, Expr::is_named_expr) => other("with a :="),
        [_] if holds(&generator.elt, Expr::is_await_expr) => other("with an await"),
        [one] if !one.is_async => check(&generator.elt, expected).map(|check| Shape::Each {
            any,
            check,
            item: &generator.elt,
            target: &one.target,
            reading: &one.iter,
        }),
        [_] => None,
        [_, _] => other("with two for"),
        [_, _, _] => other("with three for"),
        _ => other("with more than three for"),
    }
}
