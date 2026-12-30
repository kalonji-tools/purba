//! Whether each suppression of a module is used.

use purba_errors::Suppressed;

use crate::purba_comment::{Sites, Suppression};
use crate::strict_check::{COMPUTED_EXPECTED, NOT_REPEATABLE, SAME_INPUTS};
use crate::{Reason, Refused, TestId};

/// Each suppression of a module, beside how many tests it reaches, at how many
/// of them purba judged it, and whether purba counts it as used.
#[derive(Debug, Clone)]
pub struct Ledger {
    entries: Vec<Line>,
    /// Whether the module has a test, whether purba can call it or not.
    has_test: bool,
}

/// One suppression of a [`Ledger`], and what the run made of it.
#[derive(Debug, Clone)]
struct Line {
    suppression: Suppression,
    reaches: usize,
    judged: usize,
    used: bool,
}

impl Ledger {
    /// The suppressions of `sites`, each beside how many tests of `tests` and
    /// `refused` it reaches.
    pub fn new(sites: &Sites, tests: &[TestId], refused: &[Refused]) -> Self {
        let entries: Vec<Line> = sites
            .all()
            .into_iter()
            .map(|suppression| Line {
                suppression,
                reaches: 0,
                judged: 0,
                used: false,
            })
            .collect();
        let mut ledger = Self {
            entries,
            has_test: !tests.is_empty() || !refused.is_empty(),
        };
        for test in tests.iter().chain(refused.iter().map(Refused::test)) {
            for reaching in &test.reaching {
                if let Some(entry) = ledger.entry(reaching) {
                    entry.reaches += 1;
                }
            }
        }
        ledger
    }

    /// The entry of the suppression at the line of `reaching`.
    fn entry(&mut self, reaching: &Suppression) -> Option<&mut Line> {
        self.entries
            .iter_mut()
            .find(|entry| entry.suppression.line == reaching.line)
    }

    /// Judges each suppression of a check that selection sees that reaches
    /// `test`. Such a suppression counts as used when the test suppressed its
    /// check.
    pub fn read(&mut self, test: &TestId) {
        self.judge(test, false);
    }

    /// [`Ledger::read`], where `cases_unjudged` says that selection judged no
    /// case of `test`. A suppression of a check that a case breaks then stays
    /// unjudged, unless the test itself used it.
    fn judge(&mut self, test: &TestId, cases_unjudged: bool) {
        let of_a_case = [SAME_INPUTS.name, COMPUTED_EXPECTED.name];
        for reaching in &test.reaching {
            let used = test
                .suppressed
                .iter()
                .any(|verdict| verdict.check == reaching.check);
            if reaching.seen_by_execution() {
                // Execution judges a check that both parts see, and the use
                // of selection counts too.
                if used
                    && reaching.seen_by_both()
                    && let Some(entry) = self.entry(reaching)
                {
                    entry.used = true;
                }
                continue;
            }
            if !used && cases_unjudged && of_a_case.contains(&reaching.check) {
                continue;
            }
            if let Some(entry) = self.entry(reaching) {
                entry.judged += 1;
                entry.used |= used;
            }
        }
    }

    /// Judges each suppression of a check that execution sees that reaches
    /// `test`, when execution read the paths of its case. Such a suppression
    /// counts as used when a warning of `suppressed` names its check.
    pub fn ran(&mut self, test: &TestId, suppressed: &Suppressed) {
        if !suppressed.judged {
            return;
        }
        for reaching in &test.reaching {
            if !reaching.seen_by_execution() {
                continue;
            }
            let used = suppressed
                .warnings
                .iter()
                .any(|warning| warning.check == reaching.check);
            if let Some(entry) = self.entry(reaching) {
                entry.judged += 1;
                entry.used |= used;
            }
        }
    }

    /// Judges each suppression of a check that selection sees that reaches the
    /// refused test, unless purba cannot call the test. A refusal that blocks
    /// each case of the test leaves each case unjudged.
    pub fn refused(&mut self, refused: &Refused) {
        if !refused.reasons.iter().any(Reason::cannot_call) {
            self.judge(&refused.test, !refused.blocked().is_empty());
        }
    }

    /// The words of each unused suppression that purba judged at each test it
    /// reaches, in source order. It never names one of a test that does not
    /// repeat, since such a test can agree with itself in one run.
    pub fn unused(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|entry| !entry.used && entry.judged == entry.reaches)
            .filter(|entry| entry.suppression.check != NOT_REPEATABLE.name)
            .map(|entry| self.words(entry))
            .collect()
    }

    /// The words of the unused suppression of `entry`. One that reaches no test
    /// names what suppresses its check in its place, or that the module has no
    /// test.
    fn words(&self, entry: &Line) -> String {
        let Suppression {
            check, line, test, ..
        } = &entry.suppression;
        match (test, entry.reaches) {
            (None, 0) if !self.has_test => {
                format!("line {line} suppresses {check} in a module with no test")
            }
            (None, 0) => format!(
                "line {line} suppresses {check}, which each test of the module suppresses itself"
            ),
            (None, _) => {
                format!("line {line} suppresses {check}, which no test of the module breaks")
            }
            (Some(test), 0) => {
                // A test takes the first of its own suppressions of a check, so
                // the first in source order is the one that reaches it.
                let first = self
                    .entries
                    .iter()
                    .find(|other| {
                        other.suppression.check == *check
                            && other.suppression.test.as_ref() == Some(test)
                    })
                    .map_or(*line, |other| other.suppression.line);
                format!(
                    "line {line} suppresses {check}, \
                     which line {first} already suppresses for {test}"
                )
            }
            (Some(test), _) => {
                format!("line {line} suppresses {check}, which {test} does not break")
            }
        }
    }
}
