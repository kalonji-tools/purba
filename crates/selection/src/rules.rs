//! The rules that selection reads from the body of a test.

use std::collections::HashSet;

use purba_parsing::{Module, Reads, Shape, TestFacts, inputs_of};
use ruff_python_ast::{Expr, StmtFunctionDef};
use ruff_text_size::{Ranged, TextSize};

use crate::except::passing_excepts;
use crate::framework::Outside;
use crate::{Lookup, Reason, on_one_line};
use crate::{approx, expect, framework, patch};

/// Each name that `target`, the target of the `for` of an `all()` or an
/// `any()`, binds.
fn bound_by(target: &Expr) -> Vec<&str> {
    let mut names = Vec::new();
    let mut pending = vec![target];
    while let Some(target) = pending.pop() {
        match target {
            Expr::Name(name) => names.push(name.id.as_str()),
            Expr::Tuple(tuple) => pending.extend(&tuple.elts),
            Expr::List(list) => pending.extend(&list.elts),
            Expr::Starred(starred) => pending.push(&starred.value),
            _ => {}
        }
    }
    names
}

/// What an expected side that is neither a literal nor an input is: a bare
/// name by its name, and any other side by its text on one line.
pub fn no_literal(side: &Expr, source: &str) -> String {
    match side {
        Expr::Name(name) => format!("compares to the name {}", name.id),
        _ => format!("computes {}", on_one_line(&source[side.range()])),
    }
}

/// Each fault of the rules that selection reads from the body of `function`,
/// in source order: an expectation that is not one comparison, an `all()` or an
/// `any()` of another shape, an expected value that is not a literal, a type of
/// an `isinstance` that is no class by its name, a patch, a mock with no spec,
/// an import of another test framework, in the body or in `outside`, and an
/// `except` that only passes. The argument of a `startswith` or an `endswith`
/// is an expected value. The check of each item of an `all()` or an `any()`
/// keeps these rules, and its target is a name that the test binds. Each patch comes
/// once for each target of a line, each mock with no spec once for each line,
/// and each import once for each module of a line.
pub fn faults_of<'a>(
    function: &'a StmtFunctionDef,
    own: &TestFacts<'a>,
    module: &Module,
    lookup: &Lookup<'a, '_>,
    outside: &Outside<'_>,
) -> Vec<Reason> {
    let line = |offset: TextSize| module.position(offset).line();
    let mut faults: Vec<(TextSize, Reason)> = Vec::new();
    let is_input = |name: &str| own.parameters.contains(name);
    let is_approx = |call: &_| lookup.is_approx(call);
    let valued = |side: &'a Expr| Some((side, inputs_of(side, is_input, is_approx)));
    for (assert, shape) in &own.ending {
        let start = assert.start();
        let (check, target) = match *shape {
            Shape::Check(check) => (check, None),
            Shape::Each { check, target, .. } => (check, Some(target)),
            Shape::OtherEach { function, shape } => {
                faults.push((start, Reason::EachShape(line(start), function, shape)));
                continue;
            }
            Shape::Other => {
                faults.push((start, Reason::NotOneComparison(line(start))));
                continue;
            }
        };
        faults.extend(approx::faults(check, start, lookup, module));
        // The expected side, and its inputs when it is an expected value.
        let expected = match check {
            purba_parsing::Check::Compare {
                left,
                right,
                expected,
                ..
            } => valued(expected.of(left, right)),
            purba_parsing::Check::Read {
                read: Reads::Start | Reads::End,
                other: Some(argument),
                ..
            } => valued(argument),
            purba_parsing::Check::Read {
                read: Reads::Instance,
                other: Some(kind),
                ..
            } => {
                let targets = target.map_or_default(bound_by);
                match purba_parsing::class_inputs(
                    kind,
                    |name| own.parameters.contains(name),
                    |name| own.locals.contains(name) || targets.contains(&name),
                ) {
                    Ok(names) => faults.extend(
                        names
                            .into_iter()
                            .map(|name| (start, Reason::ClassInput(line(start), name.to_owned()))),
                    ),
                    Err(part) => faults.push((
                        start,
                        Reason::NoClass(line(start), no_literal(part, module.source())),
                    )),
                }
                None
            }
            purba_parsing::Check::Read { .. } => None,
        };
        match expected {
            Some((_, Some(names))) => faults.extend(
                names
                    .into_iter()
                    .map(|name| (start, Reason::Input(line(start), name.to_owned()))),
            ),
            Some((side, None)) => faults.push((
                start,
                Reason::NoLiteral(line(start), no_literal(side, module.source())),
            )),
            None => {}
        }
    }
    let mut targets = HashSet::new();
    let mut mocks = HashSet::new();
    for (offset, fault) in patch::faults(&function.body, lookup, module.source()) {
        let at = line(offset);
        match fault {
            patch::Fault::Patched(target) if targets.insert((at, target.clone())) => {
                faults.push((offset, Reason::Patched(at, target)));
            }
            patch::Fault::WithoutSpec if mocks.insert(at) => {
                faults.push((offset, Reason::WithoutSpec(at)));
            }
            _ => {}
        }
    }
    let mut modules = HashSet::new();
    for (offset, name) in framework::imports(&function.body, lookup)
        .into_iter()
        .chain(outside.imports.iter().cloned())
    {
        let at = line(offset);
        if modules.insert((at, name.clone())) {
            faults.push((offset, Reason::Imported(at, name)));
        }
    }
    for (offset, kind, star) in passing_excepts(own, module.source()) {
        faults.push((offset, Reason::TypeAlone(line(offset), kind, star)));
    }
    faults.extend(expect::faults(own, lookup, module.source(), line));
    faults.sort_by_key(|(offset, _)| *offset);
    faults.into_iter().map(|(_, fault)| fault).collect()
}
