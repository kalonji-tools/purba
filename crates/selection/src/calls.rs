//! Each call of `case` in a module, and the name of its own of each.

use std::collections::{HashMap, HashSet};
use std::fmt;

use purba_config::FromRoot;
use purba_kit::{CASE, MODULE};
use purba_parsing::{Arms, Enter, Facts, Node, walk};
use ruff_python_ast::{Expr, ExprCall};
use ruff_text_size::{Ranged, TextSize};

use crate::case::own_name;

/// A `case(…)` of a module, as selection reads it from the module's text.
struct Call<'m> {
    /// Where the call starts.
    at: TextSize,
    /// The text of its first argument, on one line, which names its test.
    test: String,
    /// Its name of its own, or `None` when it has none.
    name: Option<&'m str>,
}

/// Each `case(…)` of the module that `facts` reads, in source order, at any
/// depth. A `case(…)` is a call of a name that the module imports from
/// `purba.case`, or of `case` on a name that the module imports as `purba`. A
/// call with no argument by position names no test, and is not one.
fn of<'m>(facts: &Facts<'m>) -> Vec<Call<'m>> {
    let source = facts.module().source();
    let mut found = Vec::new();
    for statement in &facts.module().syntax().body {
        let mut calls = Calls {
            imports: facts.imports(),
            found: Vec::new(),
        };
        walk([Node::Stmt(statement)], &mut calls);
        for call in calls.found {
            let Some(test) = call.arguments.args.first() else {
                continue;
            };
            found.push(Call {
                at: call.start(),
                test: on_one_line(&source[test.range()]),
                name: own_name(statement, call.range(), facts.bindings()),
            });
        }
    }
    found
}

/// What selection reads of the `case(…)` of a module.
pub struct Cases<'m> {
    /// The names of the cases of each test, by the name of the test, in
    /// source order.
    pub of: HashMap<String, Vec<&'m str>>,
    /// Each `case(…)` with no name of its own, where it starts.
    pub nameless: Vec<(TextSize, Nameless)>,
}

/// The cases of the module at `path`. A test counts when it sits at the
/// module's level, outside a class. A `case(…)` with a name of its own whose
/// first argument names no such test counts nowhere.
pub fn read<'m>(path: &FromRoot, facts: &Facts<'m>) -> Cases<'m> {
    let own_tests: HashSet<&str> = facts
        .tests()
        .iter()
        .filter(|test| test.classes.is_empty())
        .filter_map(|test| test.defs.last())
        .map(|function| function.name.as_str())
        .collect();
    let mut cases = Cases {
        of: HashMap::new(),
        nameless: Vec::new(),
    };
    for call in of(facts) {
        match call.name {
            Some(name) if own_tests.contains(call.test.as_str()) => {
                cases.of.entry(call.test).or_default().push(name);
            }
            Some(_) => {}
            None => cases.nameless.push((
                call.at,
                Nameless {
                    path: path.clone(),
                    line: facts.module().position(call.at).line(),
                    test: call.test,
                },
            )),
        }
    }
    cases
}

/// A `case(…)` with no name of its own, which is a project error of its
/// module and blocks no test. Only selection constructs one. It displays the
/// words of its line.
pub struct Nameless {
    path: FromRoot,
    test: String,
    line: usize,
}

impl Nameless {
    /// The path of the module of the `case(…)`, from the root.
    #[must_use]
    pub const fn path(&self) -> &FromRoot {
        &self.path
    }

    /// The project error of the `case(…)`, in the words it displays.
    #[must_use]
    pub fn error(&self) -> purba_errors::Error {
        purba_errors::Error::project(self.to_string())
    }
}

impl fmt::Display for Nameless {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "a case of {} at line {} has no name, so the run cannot show it: bind each case \
             to a name of its own, `name = case(test, …)`, once",
            self.test, self.line
        )
    }
}

/// The text of an expression, with each run of white space as one space.
fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The walk that finds each `case(…)` of a statement.
struct Calls<'a, 'i> {
    imports: &'i HashMap<&'a str, String>,
    found: Vec<&'a ExprCall>,
}

impl<'a> Arms<'a> for Calls<'a, '_> {
    fn expr(&mut self, expr: &'a Expr) -> Enter {
        if let Expr::Call(call) = expr {
            let imported = |name: &str| self.imports.get(name).map(String::as_str);
            let is_case = match &*call.func {
                Expr::Name(name) => {
                    imported(name.id.as_str()) == Some(format!("{MODULE}.{CASE}").as_str())
                }
                Expr::Attribute(attribute) if attribute.attr.as_str() == CASE => {
                    matches!(&*attribute.value, Expr::Name(name)
                        if imported(name.id.as_str()) == Some(MODULE))
                }
                _ => false,
            };
            if is_case {
                self.found.push(call);
            }
        }
        Enter::All
    }
}
