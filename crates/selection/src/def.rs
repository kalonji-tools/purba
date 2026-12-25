//! What the `def` of a test says that purba cannot call.

use purba_parsing::{Arms, Enter, Facts, Node, walk};
use ruff_python_ast::name::UnqualifiedName;
use ruff_python_ast::{Decorator, Expr, Parameters, Stmt, StmtFunctionDef};
use ruff_text_size::{Ranged, TextSize};

use crate::piece;
use crate::{Reason, on_one_line};

/// Why purba cannot call `function`, from its `def` and its body. `first` is
/// where the first `def` of its name starts.
pub fn reasons_of(function: &StmtFunctionDef, facts: &Facts<'_>, first: TextSize) -> Vec<Reason> {
    let mut reasons = own_reasons(function, facts, None);
    let lines = rebound(function, facts, first);
    if !lines.is_empty() {
        reasons.push(Reason::Rebound(function.name.to_string(), lines));
    }
    reasons
}

/// Why purba cannot call `function`, from its `def`, its body and the names
/// that its pieces use, with no reason for the parameter `aside`.
pub fn own_reasons(
    function: &StmtFunctionDef,
    facts: &Facts<'_>,
    aside: Option<&str>,
) -> Vec<Reason> {
    let body = Body::of(&function.body);
    let mut reasons = Vec::new();
    let mut foreign = Vec::new();
    let mut roots = Vec::new();
    for decorator in &function.decorator_list {
        match piece::of(decorator, facts.imports()) {
            Some((root, fault)) => {
                reasons.extend(fault.map(Reason::Piece));
                if !roots.contains(&root) {
                    roots.push(root);
                }
            }
            None => foreign.push(decorator_name(decorator, facts.module().source())),
        }
    }
    if !foreign.is_empty() {
        reasons.push(Reason::Decorated(foreign));
    }
    for root in roots {
        let lines = piece::rebound(root, facts);
        if !lines.is_empty() {
            reasons.push(Reason::Rebound(root.to_owned(), lines));
        }
    }
    // PROTOTYPE: execution runs an `async def` test in a loop of its own case.
    if function.is_async && std::env::var_os("PURBA_PROTO_ASYNC").is_none() {
        reasons.push(Reason::Async);
    } else if body.yields {
        reasons.push(Reason::Generator);
    }
    if body.returns_value {
        reasons.push(Reason::ReturnsValue);
    }
    let mut without_default = without_default(&function.parameters);
    without_default.retain(|name| Some(name.as_str()) != aside);
    if !without_default.is_empty() {
        reasons.push(Reason::NoDefault(without_default));
    }
    reasons
}

/// A decorator's dotted name, without a call's arguments. Any other form is
/// its text, on one line.
fn decorator_name(decorator: &Decorator, source: &str) -> String {
    let mut expr = &decorator.expression;
    while let Expr::Call(call) = expr {
        expr = &call.func;
    }
    UnqualifiedName::from_expr(expr).map_or_else(
        || on_one_line(&source[expr.range()]),
        |name| name.to_string(),
    )
}

/// Each line that binds the name of `function` after the first `def` of that
/// name, which starts at `first`, or under `global` in any function, before or
/// after it. A later `def` is such a binding. In source order.
fn rebound(function: &StmtFunctionDef, facts: &Facts<'_>, first: TextSize) -> Vec<usize> {
    let name = function.name.as_str();
    let first_end = facts
        .defs()
        .iter()
        .find(|def| def.start() == first)
        .map_or(function, |def| def)
        .range
        .end();
    let mut offsets: Vec<TextSize> = facts
        .bindings()
        .get(name)
        .into_iter()
        .flatten()
        .filter(|binding| binding.in_function || binding.offset >= first_end)
        .map(|binding| binding.offset)
        .collect();
    offsets.sort_unstable();
    let mut lines: Vec<usize> = offsets
        .into_iter()
        .map(|offset| facts.module().position(offset).line())
        .collect();
    lines.dedup();
    lines
}

/// Each parameter with no default. `*args` and `**kwargs` take nothing that
/// purba must pass.
fn without_default(parameters: &Parameters) -> Vec<String> {
    parameters
        .posonlyargs
        .iter()
        .chain(&parameters.args)
        .chain(&parameters.kwonlyargs)
        .filter(|parameter| parameter.default.is_none())
        .map(|parameter| parameter.parameter.name.to_string())
        .collect()
}

/// Whether a function's own body yields, and whether it returns a value. The
/// body of a nested `def`, `lambda` or `class` is not its own, but its head is,
/// as [`Enter::Head`] gives it.
#[derive(Default)]
struct Body {
    yields: bool,
    returns_value: bool,
}

impl Body {
    fn of(statements: &[Stmt]) -> Self {
        let mut body = Self::default();
        walk(statements.iter().map(Node::Stmt), &mut body);
        body
    }
}

impl<'a> Arms<'a> for Body {
    fn stmt(&mut self, statement: &'a Stmt) -> Enter {
        match statement {
            Stmt::FunctionDef(_) | Stmt::ClassDef(_) => return Enter::Head,
            Stmt::Return(ret)
                if ret
                    .value
                    .as_deref()
                    .is_some_and(|value| !value.is_none_literal_expr()) =>
            {
                self.returns_value = true;
            }
            _ => {}
        }
        Enter::All
    }

    fn expr(&mut self, expr: &'a Expr) -> Enter {
        match expr {
            Expr::Lambda(_) => return Enter::Head,
            Expr::Yield(_) | Expr::YieldFrom(_) => self.yields = true,
            _ => {}
        }
        Enter::All
    }
}
