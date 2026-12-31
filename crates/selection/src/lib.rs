//! Selection: finds the test files under the root, names the tests of a parsed
//! module, refuses each one that purba cannot call or that breaks a rule of its
//! code, and imports nothing.

use std::collections::HashSet;
use std::fmt;

use purba_config::{FromRoot, Seconds};
use purba_errors::Warning;
use purba_parsing::{Facts, Lookup, Origin};
use ruff_text_size::{Ranged, TextSize};

mod aliases;
mod approx;
mod calls;
mod case;
mod def;
mod except;
mod expect;
mod framework;
mod ledger;
mod near;
mod no_def;
mod notice;
mod patch;
mod pattern;
mod pick;
mod piece;
mod platform;
mod purba_comment;
mod query;
mod reach;
mod reason;
mod rules;
mod stage_one;
mod strict_check;
mod suppress;
mod tag;
mod term;
mod unnamed;
mod with_cases;

pub use aliases::QUERIES;
pub use calls::Stray;
use def::{own_reasons, reasons_of};
use framework::outside_tests;
use ledger::Ledger;

pub use near::NameNear;
use no_def::without_def;
use notice::notices_of;
pub use pattern::{Pattern, Patterns, TEST_FILES};
use pick::{TestNames, names_of, picked};
pub use platform::{PLATFORM, Platform};
pub use purba_comment::Suppression;
pub use query::{Aliases, Query, Unparsed, any_of, query};
pub use reach::{Dials, Reached, Stop, files_read, reach};
use reason::{Kept, Reason};
use rules::faults_of;
pub use stage_one::{NoTestFile, TestFiles, test_files};
use strict_check::Check;
pub use strict_check::seen_by_the_run;
use suppress::suppress;
pub use tag::{TAGS, Tags, Unheld};
pub use unnamed::{Kind, Unnamed};
use with_cases::CaseFault;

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
///         limit: None,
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
    limit: Option<Seconds>,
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
            limit: None,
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

    /// The time limit that the test sets for each of its cases, if it sets one.
    #[must_use]
    pub const fn limit(&self) -> Option<Seconds> {
        self.limit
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
    // What a `case(…)` reads, which sits at the module's level.
    let no_locals = HashSet::new();
    let in_cases = Lookup::new(&[], &no_locals, imported, &outside.bound);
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
        test.limit = carried.limit;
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
                let (run, stopped) = with_cases::each(
                    &test,
                    function,
                    cases,
                    &compared,
                    module,
                    &in_cases,
                    &suppressions,
                );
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

/// `text` on one line: each line trimmed, joined by a space.
fn on_one_line(text: &str) -> String {
    text.lines().map(str::trim).collect::<Vec<_>>().join(" ")
}
