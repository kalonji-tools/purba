//! What a query picks of the tests of a module, and the names of each test.

use ruff_text_size::TextSize;

use crate::ledger::Ledger;
use crate::{Refused, TestId};
use crate::{purba_comment, term};

/// The tests of `tests` and of `refused` that `picks` picks, where each refused
/// one sits, and the ledger of the suppressions of `sites`. The ledger counts
/// every test. At each test that `picks` picks and that purba can call, it
/// judges each suppression of a check that selection sees.
pub fn picked(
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
pub struct TestNames {
    /// The id after the file of each test.
    pub ids: Vec<String>,
    /// The name of the function of each test.
    pub functions: Vec<String>,
    /// Each tag that a test carries, which the check of the table reads.
    pub tags: Vec<String>,
}

/// The names of each of `tests` and `refused`.
pub fn names_of(tests: &[TestId], refused: &[(TextSize, Refused)]) -> TestNames {
    // A case also gives the id of its test, which picks each of its cases.
    let (ids, functions) = tests
        .iter()
        .chain(
            refused
                .iter()
                .flat_map(|(_, refused)| std::iter::once(&refused.test).chain(&refused.blocked)),
        )
        .flat_map(|test| {
            let of_the_case = test.case.is_some().then(|| term::of_the_test(test));
            std::iter::once(term::after_the_file(test))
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
