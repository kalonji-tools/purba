//! Selection: finds the test files under the root, names the tests of a parsed
//! module, refuses each one that purba cannot call or that breaks a rule of its
//! code, and imports nothing.

use std::collections::HashSet;
use std::fmt;

use purba_config::FromRoot;
use purba_errors::Warning;
use purba_parsing::{Arms, Enter, Facts, Module, Node, Reads, Shape, TestFacts, origins, walk};
use ruff_python_ast::name::UnqualifiedName;
use ruff_python_ast::{
    Decorator, ExceptHandler, Expr, ExprContext, Parameters, Stmt, StmtFunctionDef,
};
use ruff_text_size::{Ranged, TextSize};

mod calls;
mod case;
mod expect;
mod framework;
mod lookup;
mod near;
mod patch;
mod pattern;
mod piece;
mod purba_comment;
mod query;
mod stage_one;
mod tag;
mod with_cases;

pub use calls::Stray;
use lookup::{Lookup, Origin};
pub use near::NameNear;
pub use pattern::{Pattern, Patterns, TEST_FILES};
use purba_comment::{Check, Ledger, suppress};
pub use purba_comment::{Suppression, seen_by_the_run};
pub use query::{
    Aliases, Dials, Kind, PLATFORM, Platform, QUERIES, Query, Reached, Stop, Unnamed, Unparsed,
    any_of, query, reach,
};
pub use stage_one::{NoTestFile, TestFiles, test_files};
pub use tag::{TAGS, Tags, Unheld};

/// A test's identity. Only selection constructs one. It displays its path,
/// then each class on the way to the test, then its function, then its case
/// when it has one, joined by `::`.
///
/// ```compile_fail,E0451
/// fn forge(path: purba_config::FromRoot) -> purba_selection::TestId {
///     purba_selection::TestId {
///         path,
///         classes: Vec::new(),
///         function: "test_one".into(),
///         suppressed: Vec::new(),
///         suppressions: Vec::new(),
///         reaching: Vec::new(),
///         notices: Vec::new(),
///         tags: Vec::new(),
///         known_failure: None,
///         case: None,
///     }
/// }
/// ```
///
/// ```compile_fail,E0616
/// fn forge(id: &mut purba_selection::TestId) { id.path = "test_b.py".into(); }
/// ```
///
/// ```compile_fail,E0616
/// fn forge(id: &mut purba_selection::TestId) { id.function = "test_two".into(); }
/// ```
///
/// ```compile_fail,E0616
/// fn forge(id: &mut purba_selection::TestId) { id.classes.clear(); }
/// ```
#[derive(Clone)]
pub struct TestId {
    path: FromRoot,
    classes: Vec<String>,
    function: String,
    suppressed: Vec<Warning>,
    suppressions: Vec<Suppression>,
    reaching: Vec<Suppression>,
    notices: Vec<String>,
    tags: Vec<String>,
    known_failure: Option<String>,
    case: Option<String>,
}

impl TestId {
    /// The test `function` of the module at `path`, in `classes`, with no
    /// suppression and no case.
    fn new(path: &FromRoot, classes: Vec<String>, function: String) -> Self {
        Self {
            case: None,
            path: path.clone(),
            classes,
            function,
            suppressed: Vec::new(),
            suppressions: Vec::new(),
            reaching: Vec::new(),
            notices: Vec::new(),
            tags: Vec::new(),
            known_failure: None,
        }
    }

    /// The id of the case named `name` of this test, with its marks.
    fn of_case(&self, name: &str) -> Self {
        Self {
            case: Some(name.to_owned()),
            ..self.clone()
        }
    }

    /// The reason of the known failure that the test carries, if any.
    #[must_use]
    pub fn known_failure(&self) -> Option<&str> {
        self.known_failure.as_deref()
    }

    /// Each verdict of selection that a suppression turned into a warning, one
    /// for each check, in the order of its first reason.
    #[must_use]
    pub fn suppressed(&self) -> &[Warning] {
        &self.suppressed
    }

    /// Each notice of the test: a line that reads a private name, in source
    /// order. A notice refuses nothing.
    #[must_use]
    pub fn notices(&self) -> &[String] {
        &self.notices
    }

    /// Each suppression that reaches the test for a check that execution sees:
    /// its own, then the module's.
    #[must_use]
    pub fn suppressions(&self) -> &[Suppression] {
        &self.suppressions
    }

    /// The path of the test's module, from the root.
    #[must_use]
    pub const fn path(&self) -> &FromRoot {
        &self.path
    }

    /// The name of the test's function.
    #[must_use]
    pub fn function(&self) -> &str {
        &self.function
    }

    /// The name of the test's case, or `None` for a test with no case.
    #[must_use]
    pub fn case(&self) -> Option<&str> {
        self.case.as_deref()
    }
}

impl fmt::Display for TestId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.path.display())?;
        for class in &self.classes {
            write!(formatter, "::{class}")?;
        }
        write!(formatter, "::{}", self.function)?;
        if let Some(case) = &self.case {
            write!(formatter, "::{case}")?;
        }
        Ok(())
    }
}

/// A test that purba cannot call, and why. Only selection constructs one. It
/// displays every reason, joined with `; `.
///
/// ```compile_fail,E0451
/// fn forge(test: purba_selection::TestId) -> purba_selection::Refused {
///     purba_selection::Refused { test, reasons: Vec::new(), blocked: Vec::new() }
/// }
/// ```
pub struct Refused {
    test: TestId,
    reasons: Vec<Reason>,
    /// Each case of the test that the refusal blocks.
    blocked: Vec<TestId>,
}

impl Refused {
    /// The refusal of `test` for `reasons`. Where a reason is
    /// `default-with-cases`, it blocks each of `cases`.
    fn of(test: TestId, reasons: Vec<Reason>, cases: Option<&Vec<calls::Case<'_>>>) -> Self {
        let blocks = reasons
            .iter()
            .any(|reason| matches!(reason, Reason::DefaultWithCases(..)));
        let blocked = cases
            .filter(|_| blocks)
            .into_iter()
            .flatten()
            .map(|case| test.of_case(case.name))
            .collect();
        Self {
            test,
            reasons,
            blocked,
        }
    }

    /// The test that selection refuses.
    #[must_use]
    pub const fn test(&self) -> &TestId {
        &self.test
    }

    /// Each case of the test that the query picks, where the refusal blocks
    /// each case of the test: a test with cases that keeps a default.
    #[must_use]
    pub fn blocked(&self) -> &[TestId] {
        &self.blocked
    }

    /// What blocks each case of [`Refused::blocked`], in the words of its line.
    #[must_use]
    pub fn cause(&self) -> String {
        format!("{} keeps a default beside its cases", self.test.function)
    }

    /// The project error of the test, in the words of each reason.
    #[must_use]
    pub fn error(&self) -> purba_errors::Error {
        purba_errors::Error::project(self.to_string())
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, reason) in self.reasons.iter().enumerate() {
            if index > 0 {
                formatter.write_str("; ")?;
            }
            if let Some(check) = reason.check() {
                write!(formatter, "[{}] ", check.name)?;
            }
            write!(formatter, "{reason}")?;
        }
        Ok(())
    }
}

enum Reason {
    /// A fault of a `# purba:` comment of the test.
    Fault(String),
    /// A tag of the test that the table does not hold, or that it carries
    /// twice: its words.
    Tag(String),
    /// A piece of the kit on the test that selection refuses: its words.
    Piece(&'static str),
    Decorated(Vec<String>),
    Async,
    Generator,
    ReturnsValue,
    NoDefault(Vec<String>),
    Rebound(String, Vec<usize>),
    NoDef(String, Vec<usize>),
    Under(&'static str),
    Method,
    NotOneComparison(usize),
    /// An `all()` or an `any()` of another shape: its line, its function, and
    /// the words of its shape.
    EachShape(usize, &'static str, &'static str),
    /// An expected side that is neither a literal nor an input: its line, and
    /// what the side is.
    NoLiteral(usize, String),
    Input(usize, String),
    /// A part of the type of an `isinstance` that is no class by its name:
    /// its line, and what the part is.
    NoClass(usize, String),
    /// An input that an `isinstance` takes as its type: its line, and its
    /// name.
    ClassInput(usize, String),
    Patched(usize, String),
    WithoutSpec(usize),
    Imported(usize, String),
    /// An `except` that only passes: its line, its type as written or `None`
    /// for a bare `except:`, and whether it is an `except*`.
    TypeAlone(usize, Option<String>, bool),
    /// A fault of a `raises` or a `warns` of the kit.
    Expect(expect::Fault),
    /// The defaults of a test with cases: the test, and each input with a
    /// default.
    DefaultWithCases(String, Vec<Kept>),
    /// A fault of one case of a test with cases.
    Case(CaseFault),
}

/// A fault of one case of a test with cases.
enum CaseFault {
    /// An input with no default that the case leaves out: the case, its line,
    /// the input, and the test.
    LeftOut(String, usize, String, String),
    /// The inputs of an earlier case: the case, the earlier case, and its line.
    SameInputs(String, String, usize),
    /// Values by position: the case, how many, and the input that each fills.
    ByPosition(String, usize, Vec<String>),
    /// Inputs that the case unpacks: the case, its line, by which star, the
    /// test, each input of the test, each value that the case unpacks with its
    /// star, and the `**kwargs` of the test, else its `*args`.
    Unpacks(
        String,
        usize,
        &'static str,
        String,
        Vec<String>,
        Vec<String>,
        Option<String>,
    ),
    /// A key that the test does not take: the case, its line, the key, the
    /// test, each input of the test, and the `**kwargs` of the test, else its
    /// `*args`.
    NoKey(String, usize, String, String, Vec<String>, Option<String>),
    /// A value that is no literal, which the case gives an input that the
    /// test compares to: the case, the input, the text of the value, and its
    /// line.
    Given(String, String, String, usize),
    /// A value that is no name and no dotted name, which the case gives an
    /// input that an `isinstance` takes as its type: the case, the input, the
    /// text of the value, and its line.
    GivenClass(String, String, String, usize),
}

impl CaseFault {
    /// The strict check that gives this fault, or `None` for a fault that
    /// says purba cannot build the case.
    const fn check(&self) -> Option<&'static Check> {
        match self {
            Self::SameInputs(..) => Some(&purba_comment::SAME_INPUTS),
            Self::ByPosition(..) => Some(&purba_comment::VALUE_BY_POSITION),
            Self::Given(..) | Self::GivenClass(..) => Some(&purba_comment::COMPUTED_EXPECTED),
            Self::LeftOut(..) | Self::Unpacks(..) | Self::NoKey(..) => None,
        }
    }
}

impl fmt::Display for CaseFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LeftOut(case, line, input, test) => write!(
                formatter,
                "{case} (line {line}) gives no {input}, an input of {test} with no default: \
                 give {input}=… in {case}"
            ),
            Self::SameInputs(case, earlier, line) => write!(
                formatter,
                "{case} gives the inputs of {earlier} (line {line}): \
                 give it inputs of its own, or remove it"
            ),
            Self::ByPosition(case, 1, inputs) => write!(
                formatter,
                "{case} passes 1 input by position: name it: {}",
                each_key(inputs)
            ),
            Self::ByPosition(case, count, inputs) => write!(
                formatter,
                "{case} passes {count} inputs by position: name each: {}",
                each_key(inputs)
            ),
            Self::Unpacks(case, line, star, test, inputs, _, _) if !inputs.is_empty() => write!(
                formatter,
                "{case} (line {line}) unpacks its inputs with {star}: name each input, as \
                 case({test}, {})",
                each_key(inputs)
            ),
            Self::Unpacks(case, line, star, test, _, unpacked, rest) => {
                write!(
                    formatter,
                    "{case} (line {line}) unpacks its inputs with {star}: add each input to \
                     {test}, or drop {} from {case}",
                    unpacked.join(" and ")
                )?;
                rest.as_ref().map_or(Ok(()), |rest| {
                    write!(formatter, "; {rest} takes no key of a case")
                })
            }
            Self::NoKey(case, line, key, test, inputs, rest) => {
                write!(
                    formatter,
                    "{case} (line {line}) gives {key}, which is no input of {test}: "
                )?;
                let names: Vec<&str> = inputs.iter().map(String::as_str).collect();
                match purba_config::close(key, &names) {
                    Some(near) => write!(formatter, "did you mean {near}?"),
                    None if names.is_empty() => {
                        write!(
                            formatter,
                            "add the input {key} to {test}, or drop {key} from {case}"
                        )?;
                        rest.as_ref().map_or(Ok(()), |rest| {
                            write!(formatter, "; {rest} takes no key of a case")
                        })
                    }
                    None => write!(formatter, "{test} takes {}", names.join(", ")),
                }
            }
            Self::Given(case, input, value, line) => write!(
                formatter,
                "{case} gives {input} the value {value} (line {line}), \
                 and an expected value is a literal"
            ),
            Self::GivenClass(case, input, value, line) => write!(
                formatter,
                "{case} gives {input} the value {value} (line {line}), \
                 and isinstance takes a class by its name"
            ),
        }
    }
}

/// An input with a default of a test with cases: its name, the text of its
/// default, and each case that leaves it out, beside the line of that case.
struct Kept {
    input: String,
    default: String,
    lacking: Vec<(String, usize)>,
}

impl Reason {
    /// The strict check that gives this reason, or `None` for a reason that
    /// says purba cannot call the test, or for a fault of a suppression.
    const fn check(&self) -> Option<&'static Check> {
        Some(match self {
            Self::Decorated(_) => &purba_comment::FOREIGN_DECORATOR,
            Self::ReturnsValue => &purba_comment::RETURNED_VALUE,
            Self::Rebound(..) => &purba_comment::NAME_BOUND_AGAIN,
            Self::NoDef(..) => &purba_comment::NAME_WITHOUT_DEF,
            Self::Under(_) => &purba_comment::DEF_UNDER_BLOCK,
            Self::NotOneComparison(_) | Self::EachShape(..) => &purba_comment::NOT_ONE_COMPARISON,
            Self::NoLiteral(..) | Self::Input(..) | Self::NoClass(..) | Self::ClassInput(..) => {
                &purba_comment::COMPUTED_EXPECTED
            }
            Self::Patched(..) => &purba_comment::PATCHED_NAME,
            Self::WithoutSpec(_) => &purba_comment::MOCK_WITHOUT_SPEC,
            Self::Imported(..) => &purba_comment::FOREIGN_FRAMEWORK,
            Self::TypeAlone(..) => &purba_comment::TYPE_ALONE,
            Self::Expect(fault) => fault.check(),
            Self::DefaultWithCases(..) => &purba_comment::DEFAULT_WITH_CASES,
            Self::Case(fault) => return fault.check(),
            Self::Fault(_)
            | Self::Tag(_)
            | Self::Piece(_)
            | Self::Async
            | Self::Generator
            | Self::NoDefault(_)
            | Self::Method => {
                return None;
            }
        })
    }

    /// Whether this reason holds in a test with cases. Each case gives the
    /// inputs of such a test, so a parameter needs no default, and each case
    /// gives the value of an input that the test compares to.
    const fn holds_with_cases(&self) -> bool {
        !matches!(
            self,
            Self::NoDefault(_) | Self::Input(..) | Self::ClassInput(..)
        )
    }

    /// The rule that the expected side of this reason breaks.
    const fn rule(&self) -> &'static str {
        match self {
            Self::NoClass(..) | Self::ClassInput(..) => "isinstance takes a class by its name",
            _ => "an expected value is a literal",
        }
    }

    /// The line and the name of an input that the test compares to, and
    /// whether an `isinstance` takes it as its type.
    fn compared(&self) -> Option<(usize, String, bool)> {
        match self {
            Self::Input(line, name) => Some((*line, name.clone(), false)),
            Self::ClassInput(line, name) => Some((*line, name.clone(), true)),
            _ => None,
        }
    }

    /// Whether this reason says that purba cannot call the test, or cannot
    /// build a case of it.
    const fn cannot_call(&self) -> bool {
        match self {
            Self::Async | Self::Generator | Self::NoDefault(_) | Self::Method => true,
            Self::Case(fault) => fault.check().is_none(),
            _ => false,
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fault(words) | Self::Tag(words) => formatter.write_str(words),
            Self::Piece(words) => formatter.write_str(words),
            Self::Decorated(names) if names.len() == 1 => write!(
                formatter,
                "the decorator {} is not purba's, and purba cannot see what it does",
                names[0]
            ),
            Self::Decorated(names) => write!(
                formatter,
                "the decorators {} are not purba's, and purba cannot see what they do",
                names.join(", ")
            ),
            Self::Async => formatter.write_str("purba cannot run an async test yet"),
            Self::Generator => {
                formatter.write_str("the test is a generator, and purba does not iterate it")
            }
            Self::ReturnsValue => {
                formatter.write_str("the test returns a value, and purba does not read it")
            }
            Self::NoDefault(names) if names.len() == 1 => write!(
                formatter,
                "the parameter {} has no default, and purba cannot see which fixture builds it",
                names[0]
            ),
            Self::NoDefault(names) => write!(
                formatter,
                "the parameters {} have no default, and purba cannot see which fixtures build them",
                names.join(", ")
            ),
            Self::Rebound(name, lines) if lines.len() == 1 => write!(
                formatter,
                "line {} binds {name} again, and purba cannot see what the name then holds",
                lines[0]
            ),
            Self::Rebound(name, lines) => {
                let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
                write!(
                    formatter,
                    "lines {} bind {name} again, and purba cannot see what the name then holds",
                    lines.join(", ")
                )
            }
            Self::NoDef(name, lines) if lines.len() == 1 => write!(
                formatter,
                "line {} binds {name} with no def, and purba cannot see what the name holds",
                lines[0]
            ),
            Self::NoDef(name, lines) => {
                let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
                write!(
                    formatter,
                    "lines {} bind {name} with no def, and purba cannot see what the name holds",
                    lines.join(", ")
                )
            }
            Self::Method => formatter.write_str("purba cannot call a method of a class"),
            Self::Under(keyword) => write!(
                formatter,
                "the def sits under `{keyword}`, and purba cannot see whether import binds it"
            ),
            Self::NotOneComparison(line) => write!(
                formatter,
                "line {line} is not one comparison, \
                 and an expectation compares a reading by one operator, \
                 or reads not x, isinstance(x, T), x.startswith(y) or x.endswith(y)"
            ),
            Self::EachShape(line, function, shape) => write!(
                formatter,
                "line {line} is an {function}() {shape}, and an {function}() takes one for, no if"
            ),
            Self::NoLiteral(line, side) | Self::NoClass(line, side) => {
                write!(formatter, "line {line} {side}, and {}", self.rule())
            }
            Self::Input(line, name) | Self::ClassInput(line, name) => write!(
                formatter,
                "line {line} compares to the input {name}, and {}",
                self.rule()
            ),
            Self::Patched(line, target) => write!(
                formatter,
                "line {line} patches {target}, and a stand-in enters a test as an argument"
            ),
            Self::WithoutSpec(line) => write!(
                formatter,
                "line {line} makes a mock with no spec, \
                 and a mock has the spec of what it stands for"
            ),
            Self::Imported(line, module) => write!(
                formatter,
                "line {line} imports {module}, and a test module imports no other test framework"
            ),
            Self::TypeAlone(line, kind, star) => {
                type_alone(formatter, *line, kind.as_deref(), *star)
            }
            Self::Expect(fault) => write!(formatter, "{fault}"),
            Self::DefaultWithCases(test, defaults) => kept_defaults(formatter, test, defaults),
            Self::Case(fault) => write!(formatter, "{fault}"),
        }
    }
}

/// Each of `inputs` as a key to write: `member=…, library=…`.
fn each_key(inputs: &[String]) -> String {
    inputs
        .iter()
        .map(|input| format!("{input}=…"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Writes the words of `default-with-cases` of `test`, for each input with a
/// default of `defaults`.
fn kept_defaults(formatter: &mut fmt::Formatter<'_>, test: &str, defaults: &[Kept]) -> fmt::Result {
    write!(
        formatter,
        "{test} has cases, so each case names each input: "
    )?;
    for (index, kept) in defaults.iter().enumerate() {
        let Kept {
            input,
            default,
            lacking,
        } = kept;
        if index > 0 {
            formatter.write_str("; ")?;
        }
        write!(formatter, "drop the default of {input}, `= {default}`")?;
        if !lacking.is_empty() {
            let cases: Vec<String> = lacking
                .iter()
                .map(|(case, line)| format!("{case} (line {line})"))
                .collect();
            write!(
                formatter,
                "; give `{input}={default}` in {}",
                cases.join(", ")
            )?;
        }
    }
    Ok(())
}

/// Writes the words of an `except` that only passes, at `line`, of the type
/// `kind`, or of a bare `except:` when `kind` is `None`.
fn type_alone(
    formatter: &mut fmt::Formatter<'_>,
    line: usize,
    kind: Option<&str>,
    star: bool,
) -> fmt::Result {
    let star = if star { "*" } else { "" };
    match kind {
        Some(kind) => write!(
            formatter,
            "line {line} expects {kind} by its type alone; \
             bind except{star} {kind} as e: and check str(e)"
        ),
        None => write!(
            formatter,
            "line {line} expects any raise; bind except{star} SomeError as e: and check str(e)"
        ),
    }
}

/// The tests of `module` that selection hands on, each test it refuses, and the
/// fault of its suppressions.
///
/// Selection reads the module's suppressions once. Each list keeps source order.
/// `path` is the module's path from the root. A name defined twice is
/// one test at its first `def`. Selection judges the last `def` of the name at
/// the top, or the last `def` of the name under a statement when no `def` at
/// the top binds the name. A `def` under a
/// statement at the module's level is a test that selection refuses, unless a
/// `def` at the top binds the name.
/// A `test` name that the module binds with no `def` is a test that selection
/// refuses, where a binding of it can hold a function. A refused test sits at
/// its first `def`, or else at its first binding that can hold one.
///
/// A `def` with a `test` name in a class is a test that selection refuses,
/// since purba calls a test by the name of one function. A class counts at the
/// module's level, in a block there, or in such a class. A name defined twice
/// in one class is one test, and selection judges its last `def`. The test's
/// identity names each class on the way. Its line gives the reasons of its
/// `def` and its body, but none for `self`. A binding of its name at the
/// module's level and a statement above its class give no reason either.
///
/// # Panics
///
/// In a build with the feature `fault`, when `PURBA_FAULT` is `selection`.
#[must_use]
pub fn select(path: &FromRoot, facts: &Facts<'_>) -> Selected {
    select_by(path, facts, &Tags::default(), &|_| true).0
}

/// [`select`], with only the tests that `picks` picks among the tests that
/// selection hands on and refuses. `tags` registers each tag that a test may
/// carry. It also gives the names of each test of the module, picked or not,
/// and the ledger of its suppressions. Each suppression counts every test
/// that it reaches, so one that reaches a test that `picks` does not pick
/// stays unjudged.
fn select_by(
    path: &FromRoot,
    facts: &Facts<'_>,
    tags: &Tags,
    picks: &dyn Fn(&TestId) -> bool,
) -> (Selected, TestNames, Ledger) {
    if cfg!(feature = "fault")
        && std::env::var_os("PURBA_FAULT").is_some_and(|setting| setting == "selection")
    {
        panic!("PURBA_FAULT=selection");
    }
    let module = facts.module();
    let test_defs: Vec<TextSize> = facts
        .tests()
        .iter()
        .flat_map(|test| test.defs.iter().map(Ranged::start))
        .collect();
    let sites = purba_comment::sites(facts, &test_defs);
    let imported = facts.imports();
    let outside = outside_tests(facts);
    let cases = calls::read(path, facts);
    let mut tests = Vec::new();
    let mut refused = Vec::new();
    let mut places: HashSet<&str> = HashSet::new();
    for found in facts.tests() {
        let Some(function) = found.defs.last() else {
            continue;
        };
        let first = found.first;
        let classes = found.classes.iter().map(ToString::to_string).collect();
        let mut test = TestId::new(path, classes, function.name.to_string());
        let at: Vec<TextSize> = found.defs.iter().map(Ranged::start).collect();
        let carried = sites.carried(&at, tags);
        let mut reasons: Vec<Reason> = carried.faults.into_iter().map(Reason::Fault).collect();
        if found.classes.is_empty() {
            places.insert(function.name.as_str());
            reasons.extend(found.under.map(Reason::Under));
            reasons.extend(reasons_of(function, facts, first));
        } else {
            reasons.push(Reason::Method);
            reasons.extend(own_reasons(function, facts, Some("self")));
        }
        reasons.extend(carried.tag_faults.into_iter().map(Reason::Tag));
        test.tags = carried.tags;
        test.known_failure = carried.known_failure;
        let own = found.facts();
        let lookup = Lookup::new(&function.body, &own.locals, imported, &outside.bound);
        reasons.extend(faults_of(function, own, module, &lookup, &outside));
        let named = found.classes.is_empty().then(|| function.name.as_str());
        let cases = named.and_then(|name| cases.of.get(name));
        let mut compared = Vec::new();
        if let Some(cases) = cases {
            compared = reasons.iter().filter_map(Reason::compared).collect();
            reasons.retain(Reason::holds_with_cases);
            reasons.extend(with_cases::kept_defaults(function, cases, module));
        }
        let suppressions = carried.suppressions;
        let (reasons, suppressed) = suppress(reasons, &suppressions);
        test.suppressed = suppressed;
        test.reaching.clone_from(&suppressions);
        test.suppressions = suppressions
            .iter()
            .filter(|suppression| suppression.seen_by_execution())
            .cloned()
            .collect();
        if !reasons.is_empty() {
            refused.push((first, Refused::of(test, reasons, cases)));
            continue;
        }
        test.notices = notices_of(function, module, &lookup);
        match cases {
            None => tests.push(test),
            Some(cases) => {
                let (run, stopped) =
                    with_cases::each(&test, function, cases, &compared, module, &suppressions);
                tests.extend(run);
                refused.extend(stopped);
            }
        }
    }
    refused.extend(without_def(path, facts, &places));
    refused.sort_by_key(|(offset, _)| *offset);
    let names = names_of(&tests, &refused);
    let (tests, refused_at, refused, ledger) = picked(tests, refused, &sites, picks);
    let selected = Selected {
        tests,
        refused,
        refused_at,
        near: near::names_near(path, facts),
        strays: cases.strays,
        fault: sites.module_fault(),
    };
    (selected, names, ledger)
}

/// Each test name that the module of `facts` binds with no `def`, as a test
/// that selection refuses, where its first binding sits. A name in `places`
/// has a `def`, and a binding that never holds a function does not count.
fn without_def(
    path: &FromRoot,
    facts: &Facts<'_>,
    places: &HashSet<&str>,
) -> Vec<(TextSize, Refused)> {
    let never = never_a_function(facts.statements());
    let mut refused = Vec::new();
    for (name, found) in facts.bindings() {
        if !name.starts_with("test") || places.contains(name) {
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

/// The tests of `tests` and of `refused` that `picks` picks, where each refused
/// one sits, and the ledger of the suppressions of `sites`. The ledger counts
/// every test. At each test that `picks` picks and that purba can call, it
/// judges each suppression of a check that selection sees.
fn picked(
    mut tests: Vec<TestId>,
    refused: Vec<(TextSize, Refused)>,
    sites: &purba_comment::Sites,
    picks: &dyn Fn(&TestId) -> bool,
) -> (Vec<TestId>, Vec<TextSize>, Vec<Refused>, Ledger) {
    let (each_at, each): (Vec<TextSize>, Vec<Refused>) = refused.into_iter().unzip();
    let mut ledger = Ledger::new(sites, &tests, &each);
    tests.retain(|test| picks(test));
    for test in &tests {
        ledger.read(test);
    }
    // A refusal that blocks each case of its test counts when the query picks
    // the test or one of those cases, and keeps each case that it picks.
    let (refused_at, refused): (Vec<TextSize>, Vec<Refused>) = each_at
        .into_iter()
        .zip(each)
        .filter_map(|(at, mut refused)| {
            let whole = picks(&refused.test);
            refused.blocked.retain(|case| picks(case));
            (whole || !refused.blocked.is_empty()).then_some((at, refused))
        })
        .unzip();
    for test in &refused {
        ledger.refused(test);
    }
    (tests, refused_at, refused, ledger)
}

/// The names of each test of a module, picked or not, which the check of the
/// query's terms reads.
#[derive(Debug, Clone)]
struct TestNames {
    /// The id after the file of each test.
    ids: Vec<String>,
    /// The name of the function of each test.
    functions: Vec<String>,
    /// Each tag that a test carries, which the check of the table reads.
    tags: Vec<String>,
}

/// The names of each of `tests` and `refused`.
fn names_of(tests: &[TestId], refused: &[(TextSize, Refused)]) -> TestNames {
    // A case also gives the id of its test, which picks each of its cases.
    let (ids, functions) = tests
        .iter()
        .chain(
            refused
                .iter()
                .flat_map(|(_, refused)| std::iter::once(&refused.test).chain(&refused.blocked)),
        )
        .flat_map(|test| {
            let of_the_case = test.case.is_some().then(|| query::of_the_test(test));
            std::iter::once(query::after_the_file(test))
                .chain(of_the_case)
                .map(|id| (id, test.function.clone()))
        })
        .unzip();
    let tags = tests
        .iter()
        .chain(refused.iter().map(|(_, refused)| &refused.test))
        .flat_map(|test| test.tags.iter().cloned())
        .collect();
    TestNames {
        ids,
        functions,
        tags,
    }
}

/// A line that selection gives before the run.
pub enum Before<'s> {
    /// A test that selection refuses.
    Refused(&'s Refused),
    /// A function whose name is near `test`.
    NameNear(&'s NameNear),
    /// A `case(…)` that makes no case of a test of its module.
    Stray(&'s Stray),
}

/// What selection made of a module: its tests, the tests that it refuses, each
/// name near `test`, each `case(…)` that makes no case of a test of the module,
/// and the fault of its suppressions.
pub struct Selected {
    tests: Vec<TestId>,
    refused: Vec<Refused>,
    /// Where each test of `refused` sits.
    refused_at: Vec<TextSize>,
    near: Vec<(TextSize, NameNear)>,
    strays: Vec<(TextSize, Stray)>,
    fault: Option<String>,
}

impl Selected {
    /// The tests that selection selects, in source order.
    #[must_use]
    pub fn tests(&self) -> &[TestId] {
        &self.tests
    }

    /// The tests that selection refuses, in source order.
    #[must_use]
    pub fn refused(&self) -> &[Refused] {
        &self.refused
    }

    /// Each test that selection refuses, each name near `test`, and each
    /// `case(…)` that makes no case of a test of the module, in source order.
    #[must_use]
    pub fn before_the_run(&self) -> Vec<Before<'_>> {
        let mut lines: Vec<(TextSize, Before<'_>)> = self
            .refused_at
            .iter()
            .copied()
            .zip(self.refused.iter().map(Before::Refused))
            .chain(
                self.near
                    .iter()
                    .map(|(at, near)| (*at, Before::NameNear(near))),
            )
            .chain(
                self.strays
                    .iter()
                    .map(|(at, stray)| (*at, Before::Stray(stray))),
            )
            .collect();
        lines.sort_by_key(|(at, _)| *at);
        lines.into_iter().map(|(_, line)| line).collect()
    }

    /// The project error of the faults of the module's suppressions, or `None`
    /// when there is no fault.
    ///
    /// Its words hold each fault of a suppression of the module, and each
    /// `# purba:` comment that sits above no test, joined by `; `.
    #[must_use]
    pub fn fault(&self) -> Option<purba_errors::Error> {
        self.fault.clone().map(purba_errors::Error::project)
    }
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

/// Why purba cannot call `function`, from its `def` and its body. `first` is
/// where the first `def` of its name starts.
fn reasons_of(function: &StmtFunctionDef, facts: &Facts<'_>, first: TextSize) -> Vec<Reason> {
    let mut reasons = own_reasons(function, facts, None);
    let lines = rebound(function, facts, first);
    if !lines.is_empty() {
        reasons.push(Reason::Rebound(function.name.to_string(), lines));
    }
    reasons
}

/// Why purba cannot call `function`, from its `def`, its body and the names
/// that its pieces use, with no reason for the parameter `aside`.
fn own_reasons(function: &StmtFunctionDef, facts: &Facts<'_>, aside: Option<&str>) -> Vec<Reason> {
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
    if function.is_async {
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
fn no_literal(side: &Expr, source: &str) -> String {
    match side {
        Expr::Name(name) => format!("compares to the name {}", name.id),
        _ => format!("computes {}", on_one_line(&source[side.range()])),
    }
}

/// `text` on one line: each line trimmed, joined by a space.
fn on_one_line(text: &str) -> String {
    text.lines().map(str::trim).collect::<Vec<_>>().join(" ")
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

/// Whether `name` is private: it starts with `_`, and is not a dunder such as
/// `__len__`.
fn is_private(name: &str) -> bool {
    name.starts_with('_') && !(name.len() > 4 && name.starts_with("__") && name.ends_with("__"))
}

/// Whether a part of the dotted `path` is private.
fn of_a_private_path(path: &str) -> bool {
    path.split('.').any(is_private)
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
fn faults_of<'a>(
    function: &'a StmtFunctionDef,
    own: &TestFacts<'a>,
    module: &Module,
    lookup: &Lookup<'a, '_>,
    outside: &Outside<'_>,
) -> Vec<Reason> {
    let line = |offset: TextSize| module.position(offset).line();
    let mut faults: Vec<(TextSize, Reason)> = Vec::new();
    let inputs = |side: &'a Expr| -> Option<Vec<&'a str>> {
        purba_parsing::inputs_of(side, |name| own.parameters.contains(name))
    };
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
        // The expected side, and its inputs when it is an expected value.
        let expected = match check {
            purba_parsing::Check::Compare {
                left,
                right,
                expected: None,
                ..
            } => Some((right, inputs(right).or_else(|| inputs(left)))),
            purba_parsing::Check::Read {
                read: Reads::Start | Reads::End,
                other: Some(argument),
                ..
            } => Some((argument, inputs(argument))),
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
            purba_parsing::Check::Compare { .. } | purba_parsing::Check::Read { .. } => None,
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

/// Each `except` of each `try` of a test, as `own` holds them, whose body only
/// passes, by its offset, with its type as `source` writes it, or `None` for a
/// bare `except:`, and whether it is an `except*`. A tuple gains the
/// parentheses that `as` needs after it.
fn passing_excepts(own: &TestFacts<'_>, source: &str) -> Vec<(TextSize, Option<String>, bool)> {
    let mut found = Vec::new();
    for attempt in own.tries() {
        for handler in &attempt.handlers {
            let ExceptHandler::ExceptHandler(clause) = handler;
            if only_passes(&clause.body) {
                let kind = clause.type_.as_deref().map(|kind| {
                    let text = on_one_line(&source[kind.range()]);
                    match kind {
                        Expr::Tuple(tuple) if !tuple.parenthesized => format!("({text})"),
                        _ => text,
                    }
                });
                found.push((clause.start(), kind, attempt.is_star));
            }
        }
    }
    found
}

/// Whether each statement of `body` is `pass`, `...` or a string.
fn only_passes(body: &[Stmt]) -> bool {
    body.iter().all(|statement| match statement {
        Stmt::Pass(_) => true,
        Stmt::Expr(expression) => matches!(
            &*expression.value,
            Expr::EllipsisLiteral(_) | Expr::StringLiteral(_)
        ),
        _ => false,
    })
}

/// What a test reads of another test framework outside its own body.
struct Outside<'a> {
    /// Each import outside every test, by its offset.
    imports: Vec<(TextSize, String)>,
    /// Each name that the module binds, which is then no builtin.
    bound: HashSet<&'a str>,
}

/// Each import of another test framework in the module of `facts` outside
/// every test, by its offset: at the module's level, in a block there, in a
/// helper, in a class, and in what runs when a `def` at the module's level is
/// made. A test here is a `def` at the module's level with a `test` name.
fn outside_tests<'a>(facts: &Facts<'a>) -> Outside<'a> {
    let imported = facts.imports();
    let bound: HashSet<&str> = facts.bindings().keys().copied().collect();
    let none = HashSet::new();
    let mut found = Vec::new();
    for statement in &facts.module().syntax().body {
        match statement {
            Stmt::FunctionDef(function) => {
                let made = Lookup::new(&[], &none, imported, &bound);
                found.extend(framework::made(statement, &made));
                if !function.name.starts_with("test") {
                    let locals = purba_parsing::locals(function);
                    let lookup = Lookup::new(&function.body, &locals, imported, &bound);
                    found.extend(framework::imports(&function.body, &lookup));
                }
            }
            other => {
                let statements = std::slice::from_ref(other);
                let lookup = Lookup::new(statements, &none, imported, &bound);
                found.extend(framework::imports(statements, &lookup));
            }
        }
    }
    Outside {
        imports: found,
        bound,
    }
}

/// The notice of each line of the body of `function` that reads a private
/// name, in source order: `line N reads the private name X`, once for each
/// name of a line.
fn notices_of<'a>(
    function: &'a StmtFunctionDef,
    module: &Module,
    lookup: &Lookup<'a, '_>,
) -> Vec<String> {
    let line = |offset: TextSize| module.position(offset).line();
    let mut found = Names::of(&function.body, lookup);
    found.sort_by_key(|(offset, _)| *offset);
    let mut seen = HashSet::new();
    found
        .into_iter()
        .filter(|(offset, name)| seen.insert((line(*offset), name.clone())))
        .map(|(offset, name)| format!("line {} reads the private name {name}", line(offset)))
        .collect()
}

/// Each private name that a test's body reads, by its offset: an attribute, a
/// name that a private import at the module's level binds and the body does
/// not, and a private origin of an `import` in the body. The body of a nested
/// `def`, `lambda` or `class` is the test's too.
struct Names<'a, 'l> {
    lookup: &'l Lookup<'a, 'l>,
    found: Vec<(TextSize, String)>,
}

impl<'a> Names<'a, '_> {
    fn of(statements: &'a [Stmt], lookup: &Lookup<'a, '_>) -> Vec<(TextSize, String)> {
        let mut names = Names {
            lookup,
            found: Vec::new(),
        };
        walk(statements.iter().map(Node::Stmt), &mut names);
        names.found
    }
}

impl<'a> Arms<'a> for Names<'a, '_> {
    fn stmt(&mut self, statement: &'a Stmt) -> Enter {
        if let Stmt::Import(import) = statement {
            // In the body, `import a._b` names `a._b`, though it binds `a`.
            for alias in &import.names {
                if of_a_private_path(&alias.name) {
                    self.found.push((alias.start(), alias.name.to_string()));
                }
            }
        } else {
            for (name, origin) in origins(statement) {
                if of_a_private_path(&origin) {
                    self.found.push((name.start(), origin));
                }
            }
        }
        Enter::All
    }

    fn expr(&mut self, expr: &'a Expr) -> Enter {
        match expr {
            Expr::Attribute(attribute) if is_private(&attribute.attr) => {
                self.found
                    .push((attribute.attr.start(), attribute.attr.to_string()));
            }
            Expr::Name(name) if name.ctx == ExprContext::Load => {
                if let Origin::Imported(origin) = self.lookup.origin(name.id.as_str())
                    && of_a_private_path(origin)
                {
                    self.found.push((name.start(), origin.to_owned()));
                }
            }
            _ => {}
        }
        Enter::All
    }
}
