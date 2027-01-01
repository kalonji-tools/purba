//! Each strict check: its name, its tier, and the part that sees it.

/// What a suppression of a strict check does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// It turns a violation into a warning, and the test runs.
    Practice,
    /// It does not count: an outcome would stand on what purba did not check.
    Outcome,
    /// It cannot help: purba reads no expectation of such a test.
    NoExpectation,
    /// It cannot help: the selection says which module the line of the check sits on.
    AnotherModule,
}

/// Where a breach of a strict check shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// In the text of the module, which selection reads.
    Selection,
    /// While a case runs, where execution and assertion see it.
    Run,
    /// In the text of the module, and while a case runs.
    Both,
}

/// A strict check: its name, its tier, and the part that sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Check {
    pub name: &'static str,
    pub tier: Tier,
    pub seen: Seen,
}

const fn check(name: &'static str, tier: Tier, seen: Seen) -> Check {
    Check { name, tier, seen }
}

pub const FOREIGN_DECORATOR: Check = check("foreign-decorator", Tier::Practice, Seen::Selection);
pub const FOREIGN_FRAMEWORK: Check = check("foreign-framework", Tier::Practice, Seen::Selection);
pub const NAME_BOUND_AGAIN: Check = check("name-bound-again", Tier::Practice, Seen::Selection);
pub const NOT_ONE_COMPARISON: Check = check("not-one-comparison", Tier::Practice, Seen::Selection);
pub const COMPUTED_EXPECTED: Check = check("computed-expected", Tier::Practice, Seen::Selection);
pub const PATCHED_NAME: Check = check("patched-name", Tier::Practice, Seen::Selection);
pub const MOCK_WITHOUT_SPEC: Check = check("mock-without-spec", Tier::Practice, Seen::Selection);
pub const TYPE_ALONE: Check = check("type-alone", Tier::Practice, Seen::Selection);
pub const DEF_UNDER_BLOCK: Check = check("def-under-block", Tier::NoExpectation, Seen::Selection);
pub const NAME_WITHOUT_DEF: Check = check("name-without-def", Tier::NoExpectation, Seen::Selection);
pub const RETURNED_VALUE: Check = check("returned-value", Tier::NoExpectation, Seen::Selection);
pub const CASE_OF_ANOTHER_MODULE: Check = check(
    "case-of-another-module",
    Tier::NoExpectation,
    Seen::Selection,
);
pub const DEFAULT_WITH_CASES: Check = check("default-with-cases", Tier::Practice, Seen::Selection);
pub const SAME_INPUTS: Check = check("same-inputs", Tier::Practice, Seen::Selection);
pub const VALUE_BY_POSITION: Check = check("value-by-position", Tier::Practice, Seen::Both);
pub const PIECE_HOLDS_TWO: Check = check("piece-holds-two", Tier::Practice, Seen::Selection);
pub const PIECE_SHARES_WITH: Check = check("piece-shares-with", Tier::Practice, Seen::Selection);
pub const PIECE_ARGUMENTS: Check = check("piece-arguments", Tier::NoExpectation, Seen::Selection);
pub const WARNS_IN_RAISES: Check = check("warns-in-raises", Tier::Outcome, Seen::Selection);
pub const TOLERANCE_BY_HAND: Check = check("tolerance-by-hand", Tier::Practice, Seen::Selection);
pub const NOT_REPEATABLE: Check = check("not-repeatable", Tier::Practice, Seen::Run);

/// Each strict check, once.
const CHECKS: [Check; 47] = [
    check("ignored-exception", Tier::Practice, Seen::Run),
    FOREIGN_DECORATOR,
    FOREIGN_FRAMEWORK,
    NAME_BOUND_AGAIN,
    NOT_ONE_COMPARISON,
    COMPUTED_EXPECTED,
    PATCHED_NAME,
    MOCK_WITHOUT_SPEC,
    TYPE_ALONE,
    check("second-path", Tier::Practice, Seen::Run),
    check("assert-before-expectation", Tier::Practice, Seen::Run),
    check("swallowed-raise", Tier::Practice, Seen::Run),
    check("iterator-read", Tier::Practice, Seen::Run),
    check("no-expectation", Tier::Outcome, Seen::Run),
    check("readings-differ", Tier::Outcome, Seen::Run),
    check("assert-in-reading", Tier::Outcome, Seen::Run),
    check("hook-replaced", Tier::Outcome, Seen::Run),
    check("no-item", Tier::Outcome, Seen::Run),
    check("stock-without-fingerprints", Tier::Outcome, Seen::Run),
    check("stock-changed-in-reading", Tier::Outcome, Seen::Run),
    check("stock-left-changed", Tier::Outcome, Seen::Run),
    check("stock-left-process", Tier::AnotherModule, Seen::Run),
    check("stock-parameter-set", Tier::Practice, Seen::Run),
    check("act-after-piece", Tier::Practice, Seen::Run),
    check("unexpected-warning", Tier::Practice, Seen::Run),
    check("immutable-input", Tier::Practice, Seen::Run),
    check("piece-in-helper", Tier::Practice, Seen::Run),
    check("piece-in-reading", Tier::Outcome, Seen::Run),
    check("process-left-alive", Tier::Practice, Seen::Run),
    check("task-left-pending", Tier::Practice, Seen::Run),
    check("task-raised", Tier::Practice, Seen::Run),
    check("temporary-directory-left", Tier::Practice, Seen::Run),
    check(
        "temporary-directory-changed-in-reading",
        Tier::Outcome,
        Seen::Run,
    ),
    check("file-changed-in-tree", Tier::Practice, Seen::Run),
    NOT_REPEATABLE,
    PIECE_HOLDS_TWO,
    PIECE_SHARES_WITH,
    PIECE_ARGUMENTS,
    WARNS_IN_RAISES,
    TOLERANCE_BY_HAND,
    DEF_UNDER_BLOCK,
    NAME_WITHOUT_DEF,
    RETURNED_VALUE,
    CASE_OF_ANOTHER_MODULE,
    DEFAULT_WITH_CASES,
    SAME_INPUTS,
    VALUE_BY_POSITION,
];

/// The strict check named `name`, or `None` when no check has that name.
pub fn by_name(name: &str) -> Option<&'static Check> {
    CHECKS.iter().find(|check| check.name == name)
}

/// The names of the checks of the practice tier whose breach shows while a
/// case runs. Execution writes the same names, and a test of command compares
/// the two.
pub fn seen_by_the_run() -> impl Iterator<Item = &'static str> {
    CHECKS
        .iter()
        .filter(|check| check.tier == Tier::Practice && check.seen != Seen::Selection)
        .map(|check| check.name)
}

#[cfg(test)]
mod tests {
    use super::CHECKS;

    #[test]
    fn each_strict_check_has_a_case_in_the_file_of_strictness() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/strictness.bats");
        let cases = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));

        let missing: Vec<&str> = CHECKS
            .iter()
            .map(|check| check.name)
            .filter(|check| !cases.contains(&format!("@test \"[{check}]")))
            .collect();

        assert!(missing.is_empty(), "{path} holds no case of {missing:?}");
    }
}
