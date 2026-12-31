use std::fs;
use std::path::PathBuf;

use purba_selection::Dials;

/// What selection makes of `tests/test_a.py`, which holds `source`, as lines.
/// A test that it hands on gives its id, then ` limit: ` and its time limit if it sets one.
/// A test that it refuses gives its id, ` refused: ` and its words. The module's fault comes
/// last, after ` fault: `.
fn run(name: &str, source: &str) -> Vec<String> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("timeout")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("the test removes its old folder");
    }
    fs::create_dir_all(root.join(".git")).expect("the test makes its folder and .git");
    fs::create_dir_all(root.join("tests")).expect("the test makes the folder");
    fs::write(root.join("tests/test_a.py"), source).expect("the test writes the module");
    let mut reached = purba_selection::reach(&root, None, &Dials::default())
        .expect("a run with no query reaches each test file");
    let mut lines = Vec::new();
    for path in reached.files().files.clone() {
        let module = purba_parsing::parse(&path.at(&root)).expect("the module parses");
        let selected = reached.select(&path, &purba_parsing::Facts::of(&module));
        lines.extend(selected.tests().iter().map(|test| {
            test.limit().map_or_else(
                || test.to_string(),
                |limit| format!("{test} limit: {limit}"),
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

#[test]
fn a_time_limit_above_a_def_or_its_decorator_goes_with_its_test() {
    let source = r"import functools


# purba: timeout[300 s]
def test_long():
    pass


# purba: known_failure[parser #487]
# purba: timeout[  5s  ]
# purba: suppress[foreign-decorator] the cache keeps the result of the test
@functools.cache
def test_cached():
    pass


def test_plain():
    pass
";
    assert_eq!(
        run("carried", source),
        [
            "tests/test_a.py::test_long limit: 300 s",
            "tests/test_a.py::test_cached limit: 5 s",
            "tests/test_a.py::test_plain",
        ],
        "a limit goes with its test, and purba writes each one alike"
    );
}

#[test]
fn a_wrong_time_limit_refuses_its_test_and_says_what_to_write() {
    let must = "must be a whole number of seconds, 1 or more, with its unit";
    let cases = [
        ("90", ", not 90", "90 s"),
        ("0 s", ", not 0 s", "60 s"),
        ("5 min", ", not 5 min", "60 s"),
        ("", "", "60 s"),
    ];
    for (nth, (limit, not, meant)) in cases.into_iter().enumerate() {
        let source = format!("# purba: timeout[{limit}]\ndef test_one():\n    pass\n");
        assert_eq!(
            run(&format!("wrong_{nth}"), &source),
            [format!(
                "tests/test_a.py::test_one refused: timeout at line 1 {must}{not}: \
                 write # purba: timeout[{meant}]"
            )],
            "for {limit:?}"
        );
    }
}

#[test]
fn a_second_time_limit_refuses_its_test() {
    let source = r"# purba: timeout[60 s]
# purba: timeout[60 s]
def test_twice():
    pass


def test_other():
    pass
";
    assert_eq!(
        run("twice", source),
        [
            "tests/test_a.py::test_other",
            "tests/test_a.py::test_twice refused: a time limit stands twice on the test",
        ],
        "two limits refuse their test, also when they are equal"
    );
}

#[test]
fn a_time_limit_above_no_test_is_a_fault_of_the_module() {
    let above_a_helper =
        "# purba: timeout[60 s]\ndef helper():\n    pass\n\n\ndef test_one():\n    pass\n";
    let above_a_name = "# purba: timeout[60 s]\nLIMIT = 1\n\n\ndef test_one():\n    pass\n";
    for (name, source, words) in [
        (
            "above_a_helper",
            above_a_helper,
            "line 1 sets a time limit above helper, which is no test",
        ),
        (
            "above_a_name",
            above_a_name,
            "line 1 sets a time limit above no test",
        ),
    ] {
        assert_eq!(
            run(name, source).last(),
            Some(&format!("tests/test_a.py fault: {words}")),
            "{name}"
        );
    }
}

#[test]
fn a_prefix_near_purba_refuses_a_time_limit_and_names_the_right_line() {
    assert_eq!(
        run("near", "# purb: timeout[60 s]\ndef test_one():\n    pass\n"),
        [
            "tests/test_a.py::test_one refused: line 1 starts # purb:; did you mean \
             # purba: timeout[60 s]?"
        ],
        "the comment that purba proposes keeps the limit"
    );
}
