//! Each call of `case` in a module, the name of its own of each, and the line
//! of each that makes no case of a test of the module.

use std::collections::{HashMap, HashSet};
use std::fmt;

use purba_config::FromRoot;
use purba_kit::{CASE, MODULE};
use purba_parsing::{Arms, Enter, Facts, Node, is_test_name, walk};
use ruff_python_ast::{Expr, ExprCall, Stmt};
use ruff_text_size::{Ranged, TextSize};

use crate::case::own_name;
use crate::lookup::Lookup;
use crate::purba_comment::CASE_OF_ANOTHER_MODULE;

/// A `case(…)` of a module, as selection reads it from the module's text.
struct Call<'m> {
    /// The text of its first argument, on one line, which names its test.
    test: String,
    /// Its first argument.
    first: &'m Expr,
    /// Its name of its own, or `None` when it has none.
    name: Option<&'m str>,
    /// The call itself.
    node: &'m ExprCall,
}

/// Each `case(…)` of the module that `facts` reads, in source order, at any
/// depth. A `case(…)` is a call of a name that comes from `purba.case`, or of
/// `case` on a name that comes from `purba`. A name comes from what the
/// statement at the module's level around the call imports or, for a `def`,
/// binds, and then from the module. A call with no argument by position names
/// no test, and is not one.
fn of<'m>(facts: &Facts<'m>) -> Vec<Call<'m>> {
    let source = facts.module().source();
    let bound: HashSet<&str> = facts.bindings().keys().copied().collect();
    let mut found = Vec::new();
    for statement in &facts.module().syntax().body {
        let locals = match statement {
            Stmt::FunctionDef(function) => purba_parsing::locals(function),
            _ => HashSet::new(),
        };
        let lookup = Lookup::new(
            std::slice::from_ref(statement),
            &locals,
            facts.imports(),
            &bound,
        );
        let mut calls = Calls {
            lookup: &lookup,
            found: Vec::new(),
        };
        walk([Node::Stmt(statement)], &mut calls);
        for call in calls.found {
            let Some(first) = call.arguments.args.first() else {
                continue;
            };
            found.push(Call {
                test: on_one_line(&source[first.range()]),
                first,
                name: own_name(statement, call.range(), facts.bindings()),
                node: call,
            });
        }
    }
    found
}

/// A case of a test of the module: its name of its own, and its `case(…)`,
/// whose arguments after the first give its inputs.
pub struct Case<'m> {
    pub name: &'m str,
    pub call: &'m ExprCall,
}

/// What selection reads of the `case(…)` of a module.
pub struct Cases<'m> {
    /// The cases of each test, by the name of the test, in source order.
    pub of: HashMap<String, Vec<Case<'m>>>,
    /// Each `case(…)` that makes no case of a test of the module, where it
    /// starts.
    pub strays: Vec<(TextSize, Stray)>,
}

/// The cases of the module at `path`. A test counts when it sits at the
/// module's level, outside a class.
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
        strays: Vec::new(),
    };
    for call in of(facts) {
        let at = call.node.start();
        let line = facts.module().position(at).line();
        let kind = match call.name {
            Some(name) if own_tests.contains(call.test.as_str()) => {
                cases.of.entry(call.test).or_default().push(Case {
                    name,
                    call: call.node,
                });
                continue;
            }
            Some(name) => foreign(name, line, call.first, call.test, facts.imports()),
            None => Kind::Nameless {
                line,
                test: call.test,
            },
        };
        cases.strays.push((
            at,
            Stray {
                path: path.clone(),
                kind,
            },
        ));
    }
    cases
}

/// What the `case(…)` named `case`, which starts at `line`, and whose first
/// argument `first` reads as `written` and names no test of the module, is a
/// case of. A name that starts with `test`, or that an import binds from such a
/// name, names a test of another module, and a dotted name counts by its last
/// name. Its base names the module only where an import binds the first name of
/// that base. Any other first argument names a fixture.
fn foreign(
    case: &str,
    line: usize,
    first: &Expr,
    written: String,
    imports: &HashMap<&str, String>,
) -> Kind {
    let (test, module) = match first {
        Expr::Name(name) => imports.get(name.id.as_str()).map_or_else(
            || (name.id.to_string(), None),
            |origin| {
                origin.rsplit_once('.').map_or_else(
                    || (origin.clone(), None),
                    |(module, last)| (last.to_owned(), Some(module.to_owned())),
                )
            },
        ),
        Expr::Attribute(attribute) => {
            let base = written
                .rsplit_once('.')
                .map_or(written.as_str(), |(base, _)| base);
            let (head, rest) = base.split_once('.').unwrap_or((base, ""));
            let module = imports.get(head).map(|origin| {
                if rest.is_empty() {
                    origin.clone()
                } else {
                    format!("{origin}.{rest}")
                }
            });
            (attribute.attr.to_string(), module)
        }
        _ => {
            return Kind::Fixture {
                case: case.to_owned(),
                name: written,
            };
        }
    };
    let named = matches!(first, Expr::Name(name) if is_test_name(&name.id));
    if named || is_test_name(&test) {
        Kind::OtherModule {
            case: case.to_owned(),
            line,
            test,
            module,
        }
    } else {
        Kind::Fixture {
            case: case.to_owned(),
            name: written,
        }
    }
}

/// A `case(…)` that makes no case of a test of its module.
///
/// It has no name of its own, or it is a case of a test of another module or
/// of a fixture. It is a project error of its module, and blocks no test. Only
/// selection constructs one. It displays the words of its line.
pub struct Stray {
    path: FromRoot,
    kind: Kind,
}

/// What a [`Stray`] is.
enum Kind {
    /// A `case(…)` with no name of its own: the test that it names, and its
    /// line.
    Nameless { test: String, line: usize },
    /// A case of a test of another module: its name, its line, the name of the
    /// test, and the module as its import names it, or `None` where no import
    /// binds the name.
    OtherModule {
        case: String,
        line: usize,
        test: String,
        module: Option<String>,
    },
    /// A case of a fixture: its name, and the text of its first argument.
    Fixture { case: String, name: String },
}

impl Stray {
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

impl fmt::Display for Stray {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            Kind::Nameless { test, line } => write!(
                formatter,
                "a case of {test} at line {line} has no name, so the run cannot show it: bind \
                 each case to a name of its own, `name = case(test, …)`, once"
            ),
            Kind::OtherModule {
                case,
                line,
                test,
                module,
            } => {
                let check = CASE_OF_ANOTHER_MODULE.name;
                write!(
                    formatter,
                    "[{check}] {case} (line {line}) is a case of {test}"
                )?;
                if let Some(module) = module {
                    write!(formatter, ", a test of the module {module}")?;
                }
                write!(
                    formatter,
                    ": a case sits in the module of its test, so move it beside {test}"
                )
            }
            Kind::Fixture { case, name } => write!(
                formatter,
                "{case} is a case of {name}, a fixture: a case is of a test, a function named \
                 `test…`; to set an input of the fixture {name}, give it in a case of a test: \
                 `case(test_…, x=use({name}, key=…))`, or where the test does not name \
                 {name}, `x=use(f, y=use({name}, key=…))`"
            ),
        }
    }
}

/// The text of an expression, with each run of white space as one space.
fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The walk that finds each `case(…)` of a statement.
struct Calls<'a, 'l, 'p> {
    lookup: &'l Lookup<'a, 'p>,
    found: Vec<&'a ExprCall>,
}

impl<'a> Arms<'a> for Calls<'a, '_, '_> {
    fn expr(&mut self, expr: &'a Expr) -> Enter {
        if let Expr::Call(call) = expr
            && self
                .lookup
                .qualified(&call.func)
                .is_some_and(|origin| origin == format!("{MODULE}.{CASE}"))
        {
            self.found.push(call);
        }
        Enter::All
    }
}
