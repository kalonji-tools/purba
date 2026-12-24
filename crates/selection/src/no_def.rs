//! Each test name that the module binds with no `def`.

use std::collections::HashSet;

use purba_config::FromRoot;
use purba_parsing::{Facts, is_test_name};
use ruff_python_ast::{Expr, Stmt};
use ruff_text_size::{Ranged, TextSize};

use crate::{Reason, Refused, TestId};

/// Each test name that the module of `facts` binds with no `def`, as a test
/// that selection refuses, where its first binding sits. A name in `places`
/// has a `def`, and a binding that never holds a function does not count.
pub fn without_def(
    path: &FromRoot,
    facts: &Facts<'_>,
    places: &HashSet<&str>,
) -> Vec<(TextSize, Refused)> {
    let never = never_a_function(facts.statements());
    let mut refused = Vec::new();
    for (name, found) in facts.bindings() {
        if !is_test_name(name) || places.contains(name) {
            continue;
        }
        let mut offsets: Vec<TextSize> = found
            .iter()
            .map(|binding| binding.offset)
            .filter(|offset| !never.contains(offset))
            .collect();
        if offsets.is_empty() {
            continue;
        }
        offsets.sort_unstable();
        let mut lines: Vec<usize> = offsets
            .iter()
            .map(|offset| facts.module().position(*offset).line())
            .collect();
        lines.dedup();
        let test = TestId::new(path, Vec::new(), (*name).to_string());
        refused.push((
            offsets[0],
            Refused {
                test,
                reasons: vec![Reason::NoDef((*name).to_string(), lines)],
                blocked: Vec::new(),
            },
        ));
    }
    refused
}

/// The offset of each binding at the module's level, or in a block there, that
/// never holds a function: an assignment to the name alone of a literal, a
/// comprehension or a generator expression; an `import` with no `from`; a
/// `class` with no decorator; a `del`. `statements` holds each statement at the
/// module's level and in a block there.
fn never_a_function(statements: &[&Stmt]) -> HashSet<TextSize> {
    let mut found = HashSet::new();
    for statement in statements {
        match statement {
            Stmt::Assign(assign) if is_never_a_function(&assign.value) => {
                for target in &assign.targets {
                    if let Expr::Name(name) = target {
                        found.insert(name.start());
                    }
                }
            }
            Stmt::AnnAssign(assign) if assign.value.as_deref().is_some_and(is_never_a_function) => {
                if let Expr::Name(name) = &*assign.target {
                    found.insert(name.start());
                }
            }
            Stmt::Import(import) => {
                for alias in &import.names {
                    found.insert(
                        alias
                            .asname
                            .as_ref()
                            .map_or_else(|| alias.name.start(), Ranged::start),
                    );
                }
            }
            // A decorator can bind the name of its class to a function.
            // https://docs.python.org/3/reference/compound_stmts.html#class-definitions
            Stmt::ClassDef(class) if class.decorator_list.is_empty() => {
                found.insert(class.name.start());
            }
            Stmt::Delete(delete) => {
                for target in &delete.targets {
                    if let Expr::Name(name) = target {
                        found.insert(name.start());
                    }
                }
            }
            _ => {}
        }
    }
    found
}

/// Whether `value` is never a function.
const fn is_never_a_function(value: &Expr) -> bool {
    matches!(
        value,
        Expr::List(_)
            | Expr::Tuple(_)
            | Expr::Dict(_)
            | Expr::Set(_)
            | Expr::StringLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::FString(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::ListComp(_)
            | Expr::SetComp(_)
            | Expr::DictComp(_)
            | Expr::Generator(_)
    )
}
