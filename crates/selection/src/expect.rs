//! The pieces of the kit that expect a raise or a warning, as the `with` of a
//! test holds them: `with raises(E, match=…) as caught:` and
//! `with warns(W, match=…) as caught:`.

use std::fmt;

use purba_kit::{MODULE, RAISES, WARNS};
use purba_parsing::{Arms, Enter, Node, TestFacts, walk};
use ruff_python_ast::{Expr, ExprCall, Stmt, StmtWith};
use ruff_text_size::{Ranged, TextSize};

use crate::lookup::Lookup;
use crate::purba_comment::{
    self, Check, PIECE_ARGUMENTS, PIECE_HOLDS_TWO, PIECE_SHARES_WITH, WARNS_IN_RAISES,
};
use crate::{Reason, on_one_line};

/// A fault of a piece, at the line of its `with`.
pub enum Fault {
    /// A piece that expects a type alone: its line, its type as written, and
    /// the piece as the test calls it.
    Alone(usize, String, String),
    /// A piece of more than one statement: the piece, its line, and how many.
    HoldsTwo(&'static str, usize, usize),
    /// A piece in a `with` that it shares: the piece, and its line.
    SharesWith(&'static str, usize),
    /// A piece of other arguments: the piece, its line, and what it takes.
    Arguments(&'static str, usize, String),
    /// A `raises` that holds a `warns`: the line of each.
    WarnsInRaises(usize, usize),
}

impl Fault {
    /// The strict check that gives this fault.
    pub const fn check(&self) -> &'static Check {
        match self {
            Self::Alone(..) => &purba_comment::TYPE_ALONE,
            Self::HoldsTwo(..) => &PIECE_HOLDS_TWO,
            Self::SharesWith(..) => &PIECE_SHARES_WITH,
            Self::Arguments(..) => &PIECE_ARGUMENTS,
            Self::WarnsInRaises(..) => &WARNS_IN_RAISES,
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Alone(line, kind, piece) => write!(
                formatter,
                "line {line} expects {kind} by its type alone; \
                 add match=r\"…\", or check caught.value after with {piece}({kind}) as caught:"
            ),
            Self::HoldsTwo(piece, line, count) => write!(
                formatter,
                "the {piece} at line {line} holds {count} statements, \
                 and a raises or a warns holds one statement, the one that raises or warns"
            ),
            Self::SharesWith(piece, line) => write!(
                formatter,
                "the {piece} at line {line} shares its with, \
                 and a raises or a warns takes a with of its own"
            ),
            Self::Arguments(piece, line, what) => write!(
                formatter,
                "the {piece} at line {line} takes {what}, \
                 and a raises or a warns takes one type, and match= by keyword alone"
            ),
            Self::WarnsInRaises(line, inner) => write!(
                formatter,
                "the raises at line {line} holds the warns at line {inner}; \
                 put the warns outside, around the raises"
            ),
        }
    }
}

/// Each fault of each piece of the test that `own` describes, by the offset of
/// its `with`: a `with` that a piece shares, named by its first piece, a piece
/// of more than one statement, of a tuple of types or of more than one value by
/// position, a `raises` that holds a `warns`, in its body or as a later item of
/// its `with`, a `match=` that is no literal, and a piece that expects a type
/// alone, by no `match=` or by one that every message meets, and whose
/// `caught.value` no expectation reads.
pub fn faults(
    own: &TestFacts<'_>,
    lookup: &Lookup<'_, '_>,
    source: &str,
    line: impl Fn(TextSize) -> usize,
) -> Vec<(TextSize, Reason)> {
    let mut faults = Vec::new();
    for statement in &own.statements {
        let Stmt::With(with) = statement else {
            continue;
        };
        let start = with.start();
        let at = line(start);
        let pieces: Vec<_> = with
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| Some((index, item, of(&item.context_expr, lookup)?)))
            .collect();
        let Some(&(_, _, (first, _))) = pieces.first() else {
            continue;
        };
        if with.items.len() > 1 {
            faults.push((start, Reason::Expect(Fault::SharesWith(first, at))));
        }
        for &(index, item, (piece, call)) in &pieces {
            let mut fault = |fault: Fault| faults.push((start, Reason::Expect(fault)));
            if with.body.len() > 1 {
                fault(Fault::HoldsTwo(piece, at, with.body.len()));
            }
            let args = &call.arguments.args;
            if let Some(Expr::Tuple(_)) = args.first() {
                fault(Fault::Arguments(piece, at, "a tuple of types".to_owned()));
            } else if args.len() != 1 {
                let what = format!("{} values by position", args.len());
                fault(Fault::Arguments(piece, at, what));
            }
            // A later item of the same `with` runs inside this one.
            if piece == RAISES
                && let Some(inner) = with.items[index + 1..]
                    .iter()
                    .find(|later| {
                        of(&later.context_expr, lookup).is_some_and(|(piece, _)| piece == WARNS)
                    })
                    .map(|later| later.context_expr.start())
                    .or_else(|| holds_a_warns(with, lookup))
            {
                fault(Fault::WarnsInRaises(at, line(inner)));
            }
            let pattern = args.get(1).or_else(|| {
                call.arguments
                    .keywords
                    .iter()
                    .find(|keyword| {
                        keyword
                            .arg
                            .as_ref()
                            .is_some_and(|arg| arg.as_str() == "match")
                    })
                    .map(|keyword| &keyword.value)
            });
            let every = match pattern {
                None | Some(Expr::NoneLiteral(_)) => true,
                // shortcut: two patterns stand for every message; a build that reads the
                // pattern as `re` does catches the rest.
                Some(Expr::StringLiteral(text)) => matches!(text.value.to_str(), "" | ".*"),
                Some(other) => {
                    let side = match other {
                        Expr::Name(name) => format!("the name {}", name.id),
                        _ => on_one_line(&source[other.range()]),
                    };
                    faults.push((start, Reason::NoLiteral(at, format!("gives match= {side}"))));
                    false
                }
            };
            let bound = item.optional_vars.as_deref().and_then(|bound| match bound {
                Expr::Name(name) => Some(name.id.as_str()),
                _ => None,
            });
            if every && !bound.is_some_and(|bound| reads_value(own, bound)) {
                let kind = args
                    .first()
                    .map_or_else(String::new, |kind| on_one_line(&source[kind.range()]));
                let callee = on_one_line(&source[call.func.range()]);
                faults.push((start, Reason::Expect(Fault::Alone(at, kind, callee))));
            }
        }
    }
    faults
}

/// The piece that `expr` calls, through the imports, beside its call.
fn of<'a>(expr: &'a Expr, lookup: &Lookup<'_, '_>) -> Option<(&'static str, &'a ExprCall)> {
    let Expr::Call(call) = expr else {
        return None;
    };
    let origin = lookup.qualified(&call.func)?;
    [RAISES, WARNS]
        .into_iter()
        .find(|piece| origin == format!("{MODULE}.{piece}"))
        .map(|piece| (piece, call))
}

/// The offset of the first `with` of a `warns` that the body of `with` holds,
/// at any depth outside the body of a `def`, which does not run there. The
/// body of a `class` runs where the `class` stands.
fn holds_a_warns(with: &StmtWith, lookup: &Lookup<'_, '_>) -> Option<TextSize> {
    struct Warns<'l, 'm, 'p> {
        lookup: &'l Lookup<'m, 'p>,
        found: Option<TextSize>,
    }
    impl<'a> Arms<'a> for Warns<'_, '_, '_> {
        fn stmt(&mut self, statement: &'a Stmt) -> Enter {
            if self.found.is_some() {
                return Enter::Nothing;
            }
            if let Stmt::With(inner) = statement
                && inner.items.iter().any(|item| {
                    of(&item.context_expr, self.lookup).is_some_and(|(piece, _)| piece == WARNS)
                })
            {
                self.found = Some(inner.start());
            }
            if matches!(statement, Stmt::ClassDef(_)) {
                Enter::All
            } else {
                Enter::Head
            }
        }
    }
    let mut warns = Warns {
        lookup,
        found: None,
    };
    walk(with.body.iter().map(Node::Stmt), &mut warns);
    warns.found
}

/// Whether an expectation of the test that `own` describes reads
/// `<bound>.value`.
fn reads_value(own: &TestFacts<'_>, bound: &str) -> bool {
    struct Value<'b> {
        bound: &'b str,
        found: bool,
    }
    impl<'a> Arms<'a> for Value<'_> {
        fn expr(&mut self, expr: &'a Expr) -> Enter {
            if let Expr::Attribute(attribute) = expr
                && attribute.attr.as_str() == "value"
                && matches!(&*attribute.value, Expr::Name(name) if name.id.as_str() == self.bound)
            {
                self.found = true;
            }
            Enter::All
        }
    }
    let mut value = Value {
        bound,
        found: false,
    };
    walk(
        own.ending
            .iter()
            .map(|(assert, _)| Node::Expr(&assert.test)),
        &mut value,
    );
    value.found
}
