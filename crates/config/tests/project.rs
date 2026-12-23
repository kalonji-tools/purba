use purba_config::{Dial, Level, Project};

/// A dial for the test: a whole number under `workers`, 1 by default.
static WORKERS: Dial<i64> = Dial::new("workers", read_workers, || 1);

fn read_workers(value: &toml::Value) -> Result<i64, Vec<String>> {
    value
        .as_integer()
        .ok_or_else(|| vec!["workers under [tool.purba] is not a number".to_owned()])
}

/// The table under `[tool.purba]` that `text` holds.
fn project(text: &str) -> Project {
    Project::new(text.parse().expect("the test writes TOML"))
}

#[test]
fn a_dial_with_no_key_takes_its_default_from_no_level() {
    let resolved = project("").resolve(&WORKERS).expect("no key is no error");

    assert_eq!(
        (resolved.value, resolved.level),
        (1, Level::Default),
        "the default, from no level"
    );
}

#[test]
fn a_dial_with_a_key_takes_its_value_from_the_project() {
    let resolved = project("workers = 4")
        .resolve(&WORKERS)
        .expect("a number is no error");

    assert_eq!(
        (resolved.value, resolved.level),
        (4, Level::Project),
        "the project's value, from the project's level"
    );
}

#[test]
fn a_value_that_the_dial_refuses_gives_the_dials_words() {
    assert_eq!(
        project(r#"workers = "four""#)
            .resolve(&WORKERS)
            .map(|resolved| resolved.value),
        Err(vec![
            "workers under [tool.purba] is not a number".to_owned()
        ]),
        "the words of the dial's part"
    );
}

#[test]
fn each_key_that_no_dial_owns_names_the_nearest_dial_sorted_by_key() {
    let project = project(
        r#"
worker = 4
workers = 2
test-files = []
[queries]
fast = "x"
"#,
    );
    assert_eq!(
        project.unknown(&["workers", "test-files"]),
        vec![
            "queries under [tool.purba] is no setting of purba".to_owned(),
            "worker under [tool.purba] is no setting of purba; the nearest is workers".to_owned(),
        ],
        "one line for each key that no dial owns, a table too, and none for a dial's key; a \
         key near no dial names none"
    );
}

#[test]
fn a_project_whose_keys_each_belong_to_a_dial_has_no_unknown_key() {
    assert_eq!(
        project("workers = 2").unknown(&["workers"]),
        Vec::<String>::new(),
        "each key belongs to a dial"
    );
}

#[test]
fn with_no_dial_a_key_names_no_nearest_dial() {
    assert_eq!(
        project("worker = 1").unknown(&[]),
        vec!["worker under [tool.purba] is no setting of purba".to_owned()],
        "with no dial to name, the line ends at the key"
    );
}

#[test]
fn a_key_as_near_two_dials_names_each() {
    assert_eq!(
        project("tes = 1").unknown(&["test", "tea"]),
        vec![
            "tes under [tool.purba] is no setting of purba; the nearest is test or tea".to_owned()
        ],
        "each dial one edit away, in the order of the dials"
    );
}
