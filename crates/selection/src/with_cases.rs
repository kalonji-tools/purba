//! What selection refuses of a test with cases, and of each of its cases.

use std::fmt;

use purba_errors::Warning;
use purba_parsing::{Lookup, Module, inputs_of, is_dotted_name};
use ruff_python_ast::comparable::ComparableExpr;
use ruff_python_ast::{Expr, Parameters, StmtFunctionDef};
use ruff_text_size::{Ranged, TextSize};

use crate::approx;
use crate::calls::Case;
use crate::purba_comment::Suppression;
use crate::suppress::suppress;
use crate::{Check, Kept, Reason, Refused, TestId, on_one_line, strict_check};

/// An input of a test: its name, whether a value by position fills it, and
/// its default.
struct Input<'m> {
    name: &'m str,
    by_place: bool,
    default: Option<&'m Expr>,
}

/// Each input of a test, in order. `*args` and `**kwargs` take nothing that
/// purba passes.
fn inputs(parameters: &Parameters) -> Vec<Input<'_>> {
    let positional = parameters.posonlyargs.iter().chain(&parameters.args);
    positional
        .map(|parameter| (parameter, true))
        .chain(
            parameters
                .kwonlyargs
                .iter()
                .map(|parameter| (parameter, false)),
        )
        .map(|(parameter, by_place)| Input {
            name: parameter.parameter.name.as_str(),
            by_place,
            default: parameter.default.as_deref(),
        })
        .collect()
}

/// The `**kwargs` of a test, else its `*args`, with its star.
fn rest(parameters: &Parameters) -> Option<String> {
    parameters
        .kwarg
        .as_ref()
        .map(|kwarg| format!("**{}", kwarg.name))
        .or_else(|| {
            parameters
                .vararg
                .as_ref()
                .map(|vararg| format!("*{}", vararg.name))
        })
}

/// What a `case(…)` gives after its test: each value by position, each key
/// with its value, and each value that it unpacks by `*` and by `**`.
struct Given<'m> {
    by_place: Vec<&'m Expr>,
    keys: Vec<(&'m str, &'m Expr)>,
    stars: Vec<&'m Expr>,
    doubles: Vec<&'m Expr>,
}

impl<'m> Given<'m> {
    fn of(case: &Case<'m>) -> Self {
        let mut given = Self {
            by_place: Vec::new(),
            keys: Vec::new(),
            stars: Vec::new(),
            doubles: Vec::new(),
        };
        for value in case.call.arguments.args.iter().skip(1) {
            match value {
                Expr::Starred(starred) => given.stars.push(&starred.value),
                _ => given.by_place.push(value),
            }
        }
        for keyword in &case.call.arguments.keywords {
            match &keyword.arg {
                Some(key) => given.keys.push((key.as_str(), &keyword.value)),
                None => given.doubles.push(&keyword.value),
            }
        }
        given
    }

    /// Whether it unpacks, so that selection cannot read each input it gives.
    const fn unpacks(&self) -> bool {
        !self.stars.is_empty() || !self.doubles.is_empty()
    }

    /// The text of each value that it unpacks, with its star, on one line, in
    /// the order of the case.
    fn unpacked(&self, module: &Module) -> Vec<String> {
        let written = |star: &str, value: &Expr| {
            format!("{star}{}", on_one_line(&module.source()[value.range()]))
        };
        self.stars
            .iter()
            .map(|value| written("*", value))
            .chain(self.doubles.iter().map(|value| written("**", value)))
            .collect()
    }

    /// The name of the input that each value by position fills, in order.
    fn placed<'i>(&self, inputs: &'i [Input<'_>]) -> Vec<&'i str> {
        inputs
            .iter()
            .filter(|input| input.by_place)
            .take(self.by_place.len())
            .map(|input| input.name)
            .collect()
    }

    /// The value that it gives `name`: the value of its key, or else the value
    /// by position that fills it.
    fn value(&self, inputs: &[Input<'_>], name: &str) -> Option<&'m Expr> {
        self.keys
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| *value)
            .or_else(|| {
                let place = self
                    .placed(inputs)
                    .iter()
                    .position(|input| *input == name)?;
                self.by_place.get(place).copied()
            })
    }

    /// Each input with the syntax tree of its value, by the name of the input,
    /// so that two cases with one text compare equal. A value by position
    /// counts as the input that it fills.
    fn tree(&self, inputs: &[Input<'_>]) -> Vec<(String, ComparableExpr<'m>)> {
        let placed = self.placed(inputs);
        let mut tree: Vec<(String, ComparableExpr<'m>)> = self
            .by_place
            .iter()
            .enumerate()
            .map(|(place, value)| {
                let name = placed
                    .get(place)
                    .map_or_else(|| format!("#{place}"), ToString::to_string);
                (name, ComparableExpr::from(*value))
            })
            .chain(
                self.keys
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), ComparableExpr::from(*value))),
            )
            .chain(
                self.stars
                    .iter()
                    .map(|value| ("*".to_owned(), ComparableExpr::from(*value))),
            )
            .chain(
                self.doubles
                    .iter()
                    .map(|value| ("**".to_owned(), ComparableExpr::from(*value))),
            )
            .collect();
        tree.sort_by(|left, right| left.0.cmp(&right.0));
        tree
    }
}

/// The refusal of `default-with-cases` of `function`, whose `cases` sit in
/// `module`, or `None` when no input of it has a default. A case that unpacks
/// leaves out no input.
pub fn kept_defaults(
    function: &StmtFunctionDef,
    cases: &[Case<'_>],
    module: &Module,
) -> Option<Reason> {
    let inputs = inputs(&function.parameters);
    let given: Vec<Given<'_>> = cases.iter().map(Given::of).collect();
    let defaults: Vec<Kept> = inputs
        .iter()
        .filter_map(|input| {
            let default = input.default?;
            let lacking = cases
                .iter()
                .zip(&given)
                .filter(|(_, given)| !given.unpacks() && given.value(&inputs, input.name).is_none())
                .map(|(case, _)| {
                    (
                        case.name.to_owned(),
                        module.position(case.call.start()).line(),
                    )
                })
                .collect();
            Some(Kept {
                input: input.name.to_owned(),
                default: on_one_line(&module.source()[default.range()]),
                lacking,
            })
        })
        .collect();
    (!defaults.is_empty()).then(|| Reason::DefaultWithCases(function.name.to_string(), defaults))
}

/// Each case of `test`, whose `function` has `cases` in `module`: the cases
/// that run, and each case that selection refuses, where it sits. `compared`
/// holds each input that the test compares to, beside the line of that
/// comparison and whether an `isinstance` takes it as its type. `lookup` gives
/// where a name of a case comes from. `suppressions` reach the test, and so
/// each of its cases.
pub fn each(
    test: &TestId,
    function: &StmtFunctionDef,
    cases: &[Case<'_>],
    compared: &[(usize, String, bool)],
    module: &Module,
    lookup: &Lookup<'_, '_>,
    suppressions: &[Suppression],
) -> (Vec<TestId>, Vec<(TextSize, Refused)>) {
    let inputs = inputs(&function.parameters);
    let given: Vec<Given<'_>> = cases.iter().map(Given::of).collect();
    let trees: Vec<Vec<(String, ComparableExpr<'_>)>> =
        given.iter().map(|given| given.tree(&inputs)).collect();
    let mut judged: Vec<(Vec<Reason>, Vec<Warning>)> = cases
        .iter()
        .enumerate()
        .map(|(index, case)| {
            let earlier = trees[..index].iter().position(|tree| *tree == trees[index]);
            let earlier = earlier.map(|at| {
                let line = module.position(cases[at].call.start()).line();
                (cases[at].name, line)
            });
            let given = &given[index];
            let mut reasons = faults(case, given, &inputs, function, earlier, module);
            let expected = of_expected(case, given, &inputs, compared, module, lookup);
            reasons.extend(expected);
            suppress(reasons, suppressions)
        })
        .collect();
    let (kept, body): (Vec<Warning>, Vec<Warning>) = test
        .suppressed
        .iter()
        .cloned()
        .partition(|warning| warning.check == crate::strict_check::DEFAULT_WITH_CASES.name);
    if let Some((_, first)) = judged.first_mut() {
        first.splice(0..0, body);
    }
    merge_each_check(&mut judged);
    // The warning of a kept default shows under the first case that leaves
    // out an input that has one, or under the first case when none does.
    let leaves_out = given.iter().position(|given| {
        !given.unpacks()
            && inputs
                .iter()
                .any(|input| input.default.is_some() && given.value(&inputs, input.name).is_none())
    });
    let mut run = Vec::new();
    let mut refused = Vec::new();
    for (index, (case, (reasons, warnings))) in cases.iter().zip(judged).enumerate() {
        let mut suppressed = Vec::new();
        if index == leaves_out.unwrap_or(0) {
            suppressed.extend(kept.iter().cloned());
        }
        suppressed.extend(warnings);
        let id = TestId {
            case: Some(case.name.to_owned()),
            suppressed,
            ..test.clone()
        };
        if reasons.is_empty() {
            run.push(id);
        } else {
            refused.push((
                case.call.start(),
                Refused {
                    test: id,
                    reasons,
                    blocked: Vec::new(),
                },
            ));
        }
    }
    (run, refused)
}

/// Gives each check that a suppression turned into a warning in some case one
/// warning, under the first such case, which holds the words of each case. One
/// check of one test gives one suppressed verdict.
fn merge_each_check(judged: &mut [(Vec<Reason>, Vec<Warning>)]) {
    let mut holders: Vec<(String, usize)> = Vec::new();
    for index in 0..judged.len() {
        for warning in std::mem::take(&mut judged[index].1) {
            let holder = holders
                .iter()
                .find(|(check, _)| *check == warning.check)
                .map(|(_, at)| *at);
            let Some(at) = holder else {
                holders.push((warning.check.clone(), index));
                judged[index].1.push(warning);
                continue;
            };
            if let Some(held) = judged[at]
                .1
                .iter_mut()
                .find(|held| held.check == warning.check)
            {
                held.words.push_str("; ");
                held.words.push_str(&warning.words);
            }
        }
    }
}

/// Each fault of `case`, which gives `given` to the `inputs` of `function`,
/// in the order of the rows of the table of a case's breaches, but for the
/// faults of an expected value. `earlier` names the earlier case whose inputs it
/// gives, beside its line.
fn faults(
    case: &Case<'_>,
    given: &Given<'_>,
    inputs: &[Input<'_>],
    function: &StmtFunctionDef,
    earlier: Option<(&str, usize)>,
    module: &Module,
) -> Vec<Reason> {
    let name = || case.name.to_owned();
    let test = function.name.to_string();
    let starts = module.position(case.call.start()).line();
    let each = || inputs.iter().map(|input| input.name.to_owned()).collect();
    let mut reasons = Vec::new();
    if !given.unpacks() {
        reasons.extend(
            inputs
                .iter()
                .filter(|input| {
                    input.default.is_none() && given.value(inputs, input.name).is_none()
                })
                .map(|input| {
                    Reason::Case(CaseFault::LeftOut(
                        name(),
                        starts,
                        input.name.to_owned(),
                        test.clone(),
                    ))
                }),
        );
    }
    if let Some((earlier, line)) = earlier {
        reasons.push(Reason::Case(CaseFault::SameInputs(
            name(),
            earlier.to_owned(),
            line,
        )));
    }
    if !given.by_place.is_empty() {
        let placed = given
            .placed(inputs)
            .into_iter()
            .map(str::to_owned)
            .collect();
        reasons.push(Reason::Case(CaseFault::ByPosition(
            name(),
            given.by_place.len(),
            placed,
        )));
    }
    if given.unpacks() {
        let how = match (given.stars.is_empty(), given.doubles.is_empty()) {
            (false, true) => "*",
            (true, false) => "**",
            _ => "* and **",
        };
        reasons.push(Reason::Case(CaseFault::Unpacks(
            name(),
            starts,
            how,
            test.clone(),
            each(),
            given.unpacked(module),
            rest(&function.parameters),
        )));
    }
    if given.doubles.is_empty() {
        reasons.extend(
            given
                .keys
                .iter()
                .filter(|(key, _)| !inputs.iter().any(|input| input.name == *key))
                .map(|(key, _)| {
                    Reason::Case(CaseFault::NoKey(
                        name(),
                        starts,
                        (*key).to_owned(),
                        test.clone(),
                        each(),
                        rest(&function.parameters),
                    ))
                }),
        );
    }
    reasons
}

/// Each fault of a value that `case` gives an input of `compared`, which `each`
/// describes.
fn of_expected(
    case: &Case<'_>,
    given: &Given<'_>,
    inputs: &[Input<'_>],
    compared: &[(usize, String, bool)],
    module: &Module,
    lookup: &Lookup<'_, '_>,
) -> Vec<Reason> {
    let mut reasons = Vec::new();
    let mut judged: Vec<&str> = Vec::new();
    for (line, input, class) in compared {
        let taken = |value: &Expr| {
            if *class {
                is_dotted_name(value)
            } else {
                inputs_of(value, |_| false, |call| lookup.is_approx(call)).is_some()
            }
        };
        match given.value(inputs, input) {
            Some(_) if judged.contains(&input.as_str()) => {}
            Some(value) if taken(value) => {
                let faults = approx::of_value(value, lookup, module);
                if !faults.is_empty() {
                    judged.push(input);
                }
                reasons.extend(faults);
            }
            Some(value) => {
                judged.push(input);
                let written = on_one_line(&module.source()[value.range()]);
                let at = module.position(value.start()).line();
                let fault: fn(String, String, String, usize) -> CaseFault = if *class {
                    CaseFault::GivenClass
                } else {
                    CaseFault::Given
                };
                reasons.push(Reason::Case(fault(
                    case.name.to_owned(),
                    input.clone(),
                    written,
                    at,
                )));
            }
            None if !given.unpacks() => reasons.push(if *class {
                Reason::ClassInput(*line, input.clone())
            } else {
                Reason::Input(*line, input.clone())
            }),
            _ => {}
        }
    }
    reasons
}

/// A fault of one case of a test with cases.
pub enum CaseFault {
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
    pub const fn check(&self) -> Option<&'static Check> {
        match self {
            Self::SameInputs(..) => Some(&strict_check::SAME_INPUTS),
            Self::ByPosition(..) => Some(&strict_check::VALUE_BY_POSITION),
            Self::Given(..) | Self::GivenClass(..) => Some(&strict_check::COMPUTED_EXPECTED),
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
                match purba_errors::either(&purba_errors::near(key, &names)) {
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

/// Each of `inputs` as a key to write: `member=…, library=…`.
fn each_key(inputs: &[String]) -> String {
    inputs
        .iter()
        .map(|input| format!("{input}=…"))
        .collect::<Vec<_>>()
        .join(", ")
}
