//! Why selection refuses a test, and the words of each reason.

use std::fmt;

use crate::{CaseFault, Check};
use crate::{expect, strict_check};

pub enum Reason {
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
    /// A fault of an `approx`, or of a tolerance that the test checks by hand:
    /// the check that gives it, and its words.
    Approx(&'static Check, String),
    /// The defaults of a test with cases: the test, and each input with a
    /// default.
    DefaultWithCases(String, Vec<Kept>),
    /// A fault of one case of a test with cases.
    Case(CaseFault),
}

/// An input with a default of a test with cases: its name, the text of its
/// default, and each case that leaves it out, beside the line of that case.
pub struct Kept {
    pub input: String,
    pub default: String,
    pub lacking: Vec<(String, usize)>,
}

impl Reason {
    /// The strict check that gives this reason, or `None` for a reason that
    /// says purba cannot call the test, or for a fault of a suppression.
    pub const fn check(&self) -> Option<&'static Check> {
        Some(match self {
            Self::Decorated(_) => &strict_check::FOREIGN_DECORATOR,
            Self::ReturnsValue => &strict_check::RETURNED_VALUE,
            Self::Rebound(..) => &strict_check::NAME_BOUND_AGAIN,
            Self::NoDef(..) => &strict_check::NAME_WITHOUT_DEF,
            Self::Under(_) => &strict_check::DEF_UNDER_BLOCK,
            Self::NotOneComparison(_) | Self::EachShape(..) => &strict_check::NOT_ONE_COMPARISON,
            Self::NoLiteral(..) | Self::Input(..) | Self::NoClass(..) | Self::ClassInput(..) => {
                &strict_check::COMPUTED_EXPECTED
            }
            Self::Patched(..) => &strict_check::PATCHED_NAME,
            Self::WithoutSpec(_) => &strict_check::MOCK_WITHOUT_SPEC,
            Self::Imported(..) => &strict_check::FOREIGN_FRAMEWORK,
            Self::TypeAlone(..) => &strict_check::TYPE_ALONE,
            Self::Expect(fault) => fault.check(),
            Self::Approx(check, _) => check,
            Self::DefaultWithCases(..) => &strict_check::DEFAULT_WITH_CASES,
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
    pub const fn holds_with_cases(&self) -> bool {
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
    pub fn compared(&self) -> Option<(usize, String, bool)> {
        match self {
            Self::Input(line, name) => Some((*line, name.clone(), false)),
            Self::ClassInput(line, name) => Some((*line, name.clone(), true)),
            _ => None,
        }
    }

    /// Whether this reason says that purba cannot call the test, or cannot
    /// build a case of it.
    pub const fn cannot_call(&self) -> bool {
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
            Self::Approx(_, words) => write!(formatter, "{words}"),
            Self::DefaultWithCases(test, defaults) => kept_defaults(formatter, test, defaults),
            Self::Case(fault) => write!(formatter, "{fault}"),
        }
    }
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
