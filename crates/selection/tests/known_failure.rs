use std::fs;
use std::path::PathBuf;

use purba_config::Project;
use purba_selection::{Dials, TAGS, Tags};

/// `[tool.purba.tags]` with `slow`.
const SLOW: &str = "[tags]\nslow = \"takes over a second\"\n";

/// The tags that the table under `[tool.purba]`, as `text`, registers.
fn tags(text: &str) -> Tags {
    let table: toml::Table = text.parse().expect("the test writes TOML");
    Project::new(table)
        .resolve(&TAGS)
        .map(|resolved| resolved.value)
        .expect("the table is taken")
}

/// What selection makes of `tests/test_a.py`, which holds `source`, as lines.
/// A test that it hands on gives its id, then ` known failure: ` and the reason
/// if it carries one. A test that it refuses gives its id, ` refused: ` and its
/// words. The module's fault comes last, after ` fault: `.
fn run(name: &str, source: &str) -> Vec<String> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("known_failure")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("the test removes its old folder");
    }
    fs::create_dir_all(root.join(".git")).expect("the test makes its folder and .git");
    fs::create_dir_all(root.join("tests")).expect("the test makes the folder");
    fs::write(root.join("tests/test_a.py"), source).expect("the test writes the module");
    let mut reached = purba_selection::reach(
        &root,
        None,
        &Dials {
            tags: tags(SLOW),
            ..Dials::default()
        },
    )
    .expect("a run with no query reaches each test file");
    let mut lines = Vec::new();
    for path in reached.files().files.clone() {
        let module = purba_parsing::parse(&path.at(&root)).expect("the module parses");
        let selected = reached.select(&path, &purba_parsing::Facts::of(&module));
        lines.extend(selected.tests().iter().map(|test| {
            test.known_failure().map_or_else(
                || test.to_string(),
                |reason| format!("{test} known failure: {reason}"),
            )
        }));
        lines.extend(
            selected
                .refused()
                .iter()
                .map(|refused| format!("{} refused: {refused}", refused.test())),
        );
        lines.extend(
            selected
                .fault()
                .map(|error| format!("{} fault: {error}", path.display())),
        );
    }
    lines
}

fn strings(each: &[&str]) -> Vec<String> {
    each.iter().map(|&one| one.to_owned()).collect()
}

#[test]
fn a_known_failure_above_a_def_or_its_decorator_hands_on_its_reason() {
    let source = r"import functools


# purba: known_failure[parser #487]
def test_ambiguous():
    pass


# purba: tag[slow]
# purba: known_failure[  the cache  keeps a stale result  ]
# purba: suppress[foreign-decorator] the cache keeps the result of the test
@functools.cache
def test_cached():
    pass


def test_plain():
    pass


# purba: known_failure[the parser drops [1] and [2]]
def test_brackets():
    pass
";
    assert_eq!(
        run("carried", source),
        strings(&[
            "tests/test_a.py::test_ambiguous known failure: parser #487",
            "tests/test_a.py::test_cached known failure: the cache  keeps a stale result",
            "tests/test_a.py::test_plain",
            "tests/test_a.py::test_brackets known failure: the parser drops [1] and [2]",
        ]),
        "the reason runs from its bracket to the last, trimmed, and keeps each bracket inside \
         it, above the def and above a decorator among a tag and a suppression; a test with no \
         comment carries none"
    );
}

#[test]
fn a_known_failure_beside_skip_if_hands_on_its_reason() {
    let source = r#"import purba


# purba: known_failure[parser #487]
@purba.skip_if(1 + 1 == 2, "the parser is off")
def test_both():
    pass
"#;
    assert_eq!(
        run("beside-skip-if", source),
        strings(&["tests/test_a.py::test_both known failure: parser #487"]),
        "a known failure fits beside skip_if: selection refuses neither, and hands on the reason"
    );
}

#[test]
fn a_known_failure_with_no_reason_refuses_its_test() {
    let source = r"# purba: known_failure[]
def test_empty():
    pass


# purba: known_failure[   ]
def test_blank():
    pass


def test_plain():
    pass
";
    assert_eq!(
        run("no-reason", source),
        strings(&[
            "tests/test_a.py::test_plain",
            "tests/test_a.py::test_empty refused: line 1 marks a known failure with no reason, \
             and a known failure gives one",
            "tests/test_a.py::test_blank refused: line 6 marks a known failure with no reason, \
             and a known failure gives one",
        ]),
        "an empty reason and a reason of white space alone each refuse their test, and the \
         other tests run"
    );
}

#[test]
fn a_known_failure_twice_refuses_its_test() {
    let source = r"# purba: known_failure[parser #487]
# purba: known_failure[parser #488]
def test_twice():
    pass
";
    assert_eq!(
        run("twice", source),
        strings(&["tests/test_a.py::test_twice refused: a known failure stands twice on the test"]),
        "a test takes one known failure"
    );
    let same = r"# purba: known_failure[parser #487]
# purba: known_failure[parser #487]
def test_same():
    pass
";
    assert_eq!(
        run("twice-same", same),
        strings(&["tests/test_a.py::test_same refused: a known failure stands twice on the test"]),
        "one reason twice above one def stands twice too"
    );
}

#[test]
fn a_known_failure_above_each_def_of_a_test_defined_twice_counts_once() {
    let source = r"# purba: known_failure[parser #487]
def test_twice():
    pass


# purba: suppress[name-bound-again] the second def holds the fix of the first
# purba: known_failure[parser #487]
def test_twice():
    pass
";
    assert_eq!(
        run("defined-twice", source),
        strings(&["tests/test_a.py::test_twice known failure: parser #487"]),
        "one reason above each def stands once, and the test carries it"
    );
    let two = r"# purba: known_failure[parser #487]
def test_twice():
    pass


# purba: suppress[name-bound-again] the second def holds the fix of the first
# purba: known_failure[parser #488]
def test_twice():
    pass
";
    assert_eq!(
        run("defined-twice-two", two),
        strings(&["tests/test_a.py::test_twice refused: a known failure stands twice on the test"]),
        "two reasons, one above each def, stand twice"
    );
}

#[test]
fn a_known_failure_comment_that_reads_as_none_refuses_its_test() {
    let source = r"# purba: known_failure[parser #487] and more
def test_after():
    pass


# purba: known_failure(parser #487)
def test_parenthesis():
    pass
";
    let unread = |line: usize| {
        format!(
            "line {line} is a purba comment that reads as no tag, no known failure, no time \
             limit and no suppression; a tag reads # purba: tag[<word>], a known failure \
             # purba: known_failure[<reason>], a time limit # purba: timeout[<number> s], and a \
             suppression # purba: suppress[<check>] <reason>"
        )
    };
    assert_eq!(
        run("unread", source),
        vec![
            format!("tests/test_a.py::test_after refused: {}", unread(1)),
            format!("tests/test_a.py::test_parenthesis refused: {}", unread(6)),
        ],
        "nothing follows the bracket that ends the reason, and the reason sits in brackets"
    );
}

#[test]
fn a_known_failure_above_no_test_blocks_the_module() {
    let blank = r"# purba: known_failure[parser #487]

def test_ambiguous():
    pass
";
    assert_eq!(
        run("blank", blank),
        strings(&[
            "tests/test_a.py::test_ambiguous",
            "tests/test_a.py fault: line 1 marks a known failure above no test",
        ]),
        "a blank line leaves the comment above no test, so the module's fault blocks each test"
    );
    let helper = r"def test_plain():
    pass


# purba: known_failure[parser #487]
def helper():
    pass
";
    assert_eq!(
        run("helper", helper),
        strings(&[
            "tests/test_a.py::test_plain",
            "tests/test_a.py fault: line 5 marks a known failure above helper, which is no test",
        ]),
        "a known failure above a function that is no test is a fault of the module"
    );
    let between = r"import functools


# purba: suppress[foreign-decorator] the cache keeps the result of the test
@functools.cache
# purba: known_failure[parser #487]
def test_cached():
    pass
";
    assert_eq!(
        run("between", between),
        strings(&[
            "tests/test_a.py::test_cached",
            "tests/test_a.py fault: line 6 marks a known failure above no test",
        ]),
        "a known failure between a decorator and its def stands above no test"
    );
}

#[test]
fn a_prefix_near_purba_names_the_known_failure() {
    let source = r"# pruba: known_failure[parser #487]
def test_ambiguous():
    pass


# Purba: known_failure[parser #487]
def test_capital():
    pass


# purba known_failure[parser #487]
def test_no_colon():
    pass


# porbo: known_failure[parser #487]
def test_two_edits():
    pass


# pruba: known_failure(parser #487)
def test_no_form():
    pass
";
    assert_eq!(
        run("near", source),
        strings(&[
            "tests/test_a.py::test_no_form",
            "tests/test_a.py::test_ambiguous refused: line 1 starts # pruba:; did you mean \
             # purba: known_failure[parser #487]?",
            "tests/test_a.py::test_capital refused: line 6 starts # Purba:; did you mean \
             # purba: known_failure[parser #487]?",
            "tests/test_a.py::test_no_colon refused: line 11 starts # purba; did you mean \
             # purba: known_failure[parser #487]?",
            "tests/test_a.py::test_two_edits refused: line 16 starts # porbo:; did you mean \
             # purba: known_failure[parser #487]?",
        ]),
        "a prefix two edits from purba:, a third of its six letters, case aside, before a known \
         failure is refused; a near prefix whose rest reads as no form is not, and carries no \
         known failure"
    );
    let module = r"# pruba: known_failure[parser #487]

def test_ambiguous():
    pass
";
    assert_eq!(
        run("near-module", module),
        strings(&[
            "tests/test_a.py::test_ambiguous",
            "tests/test_a.py fault: line 1 starts # pruba:; did you mean \
             # purba: known_failure[parser #487]?",
        ]),
        "a near prefix above no test is a fault of the module"
    );
}
