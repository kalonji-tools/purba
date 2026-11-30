use std::fs;
use std::path::PathBuf;

use purba_config::Project;
use purba_selection::{Aliases, Patterns, Platform, Stop, TAGS, Tags};

/// `[tool.purba.tags]` with `slow` and `network`.
const TWO: &str = "[tags]\nslow = \"takes over a second\"\nnetwork = \"reaches the network\"\n";

/// The tags that the table under `[tool.purba]`, as `text`, registers, or the
/// words of each error.
fn tags(text: &str) -> Result<Tags, Vec<String>> {
    let table: toml::Table = text.parse().expect("the test writes TOML");
    Project::new(table)
        .resolve(&TAGS)
        .map(|resolved| resolved.value)
}

/// What a run of `query` makes of a project whose one test file,
/// `tests/test_a.py`, holds `source`, under the tags of `declared`: the id of
/// each test that selection hands on, then for each one that it refuses, its
/// id and its words, joined by ` refused: `, then for each unused suppression,
/// its file and its words, joined by ` unused: `. Or the words of the error
/// that stops the run.
fn run(
    name: &str,
    declared: &str,
    source: &str,
    query: Option<&str>,
) -> Result<Vec<String>, String> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("tag")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("the test removes its old folder");
    }
    fs::create_dir_all(root.join(".git")).expect("the test makes its folder and .git");
    fs::create_dir_all(root.join("tests")).expect("the test makes the folder");
    fs::write(root.join("tests/test_a.py"), source).expect("the test writes the module");
    let tags = tags(declared).expect("the table is taken");
    let query = query.map(|text| purba_selection::query(text).expect("the query parses"));
    let mut reached = purba_selection::reach(
        &root,
        query.as_ref(),
        &Patterns::default(),
        &Aliases::default(),
        &Platform::default(),
        &tags,
    )
    .map_err(|stop| match stop {
        Stop::Unnamed(unnamed) => unnamed.to_string(),
        stop => panic!("only a term of a query stops this run: {stop:?}"),
    })?;
    let mut lines = Vec::new();
    for path in reached.files().files.clone() {
        let module = purba_parsing::parse(&path.at(&root)).expect("the module parses");
        let selected = reached.select(&path, &purba_parsing::Facts::of(&module));
        lines.extend(selected.tests().iter().map(ToString::to_string));
        lines.extend(
            selected
                .refused()
                .iter()
                .map(|refused| format!("{} refused: {refused}", refused.test())),
        );
    }
    reached.check().map_err(|unnamed| unnamed.to_string())?;
    lines.extend(
        reached
            .unused()
            .iter()
            .map(|(path, error)| format!("{} unused: {error}", path.display())),
    );
    Ok(lines)
}

fn strings(each: &[&str]) -> Vec<String> {
    each.iter().map(|&one| one.to_owned()).collect()
}

/// Two tests that carry `slow`, one in each form, and one with no tag.
const BOTH_FORMS: &str = r#"import purba
from purba import tag


@purba.tag("slow")
def test_slow():
    pass


@tag("slow")
def test_slow_too():
    pass


def test_plain():
    pass
"#;

#[test]
fn a_tag_in_either_form_picks_its_test() {
    assert_eq!(
        run("forms", TWO, BOTH_FORMS, Some("tag(slow)")),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_slow_too"
        ])),
        "@purba.tag and @tag after from purba import tag each carry the tag"
    );
    assert_eq!(
        run("forms-all", TWO, BOTH_FORMS, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_slow_too",
            "tests/test_a.py::test_plain"
        ])),
        "a registered tag refuses no test"
    );
}

#[test]
fn a_tag_through_an_alias_or_a_name_from_elsewhere_is_a_foreign_decorator() {
    let aliases = r#"import purba as pb
from purba import tag as t


@pb.tag("slow")
def test_module_alias():
    pass


@t("slow")
def test_name_alias():
    pass
"#;
    let foreign = |test: &str, name: &str| {
        format!(
            "tests/test_a.py::{test} refused: [foreign-decorator] the decorator {name} is not \
             purba's, and purba cannot see what it does"
        )
    };
    assert_eq!(
        run("aliases", TWO, aliases, None),
        Ok(vec![
            foreign("test_module_alias", "pb.tag"),
            foreign("test_name_alias", "t"),
        ]),
        "only @purba.tag and @tag, through an import with no alias, are purba's"
    );
    let elsewhere = r#"from helpers import tag


@tag("slow")
def test_helper():
    pass
"#;
    assert_eq!(
        run("elsewhere", TWO, elsewhere, None),
        Ok(vec![foreign("test_helper", "tag")]),
        "a tag that the module imports from elsewhere is not purba's"
    );
}

#[test]
fn a_tag_whose_name_the_module_binds_again_is_refused() {
    let name = r#"import purba
from purba import tag

tag = purba.tag


@tag("slow")
def test_name():
    pass


@purba.tag("slow")
def test_module():
    pass
"#;
    assert_eq!(
        run("bound-name", TWO, name, None),
        Ok(strings(&[
            "tests/test_a.py::test_module",
            "tests/test_a.py::test_name refused: [name-bound-again] line 4 binds tag again, \
             and purba cannot see what the name then holds"
        ])),
        "a binding of tag after its import refuses the test that uses it"
    );
    let module = r#"import purba

purba = None


@purba.tag("slow")
def test_module():
    pass
"#;
    assert_eq!(
        run("bound-module", TWO, module, None),
        Ok(strings(&[
            "tests/test_a.py::test_module refused: [name-bound-again] line 3 binds purba again, \
             and purba cannot see what the name then holds"
        ])),
        "a binding of purba after its import refuses the test that uses it"
    );
}

#[test]
fn a_test_carries_several_tags_by_several_decorators() {
    let source = r#"from purba import tag


@tag("slow")
@tag("network")
def test_both():
    pass


@tag("slow")
def test_slow():
    pass


def test_plain():
    pass
"#;
    assert_eq!(
        run("several-and", TWO, source, Some("tag(slow) & tag(network)")),
        Ok(strings(&["tests/test_a.py::test_both"])),
        "the test carries both tags"
    );
    assert_eq!(
        run("several-not", TWO, source, Some("!tag(slow)")),
        Ok(strings(&["tests/test_a.py::test_plain"])),
        "! leaves out each test that carries the tag"
    );
}

#[test]
fn a_registered_tag_that_no_test_carries_picks_nothing_and_names_nothing() {
    assert_eq!(
        run("none", TWO, BOTH_FORMS, Some("tag(network)")),
        Ok(Vec::new()),
        "the table holds network, so the term names something"
    );
}

#[test]
fn a_term_of_a_tag_that_the_table_does_not_hold_names_the_nearest() {
    assert_eq!(
        run("slwo", TWO, BOTH_FORMS, Some("tag(slwo)")),
        Err("[tool.purba.tags] holds no tag \"slwo\"; did you mean \"slow\"?".to_owned()),
        "the error names the nearest registered tag"
    );
    assert_eq!(
        run(
            "no-table",
            "",
            "def test_plain():\n    pass\n",
            Some("tag(slow)")
        ),
        Err("[tool.purba.tags] holds no tag \"slow\"".to_owned()),
        "with no registered tag, the error names none"
    );
    assert_eq!(
        run(
            "first-tag",
            TWO,
            BOTH_FORMS,
            Some("tag(slwo) | tests/absent.py")
        ),
        Err("[tool.purba.tags] holds no tag \"slwo\"; did you mean \"slow\"?".to_owned()),
        "the first term in the order of the text stops the run"
    );
    assert_eq!(
        run(
            "first-id",
            TWO,
            BOTH_FORMS,
            Some("tests/absent.py | tag(slwo)")
        ),
        Err("tests/absent.py names no test; the nearest is tests/test_a.py".to_owned()),
        "an id before the tag stops the run first"
    );
}

#[test]
fn a_string_that_no_tag_can_be_is_a_tag_that_the_table_does_not_hold() {
    let source = r#"from purba import tag


@tag("")
def test_empty():
    pass


@tag("a.b")
def test_dot():
    pass
"#;
    assert_eq!(
        run("no-tag", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_empty refused: \
             [tool.purba.tags] holds no tag \"\"; did you mean \"slow\"?",
            "tests/test_a.py::test_dot refused: \
             [tool.purba.tags] holds no tag \"a.b\"; did you mean \"slow\"?"
        ])),
        "the table holds no such key, so it holds no such tag"
    );
}

#[test]
fn a_tag_holds_letters_outside_ascii() {
    let source = r#"from purba import tag


@tag("långsam")
def test_slow():
    pass


def test_plain():
    pass
"#;
    assert_eq!(
        run(
            "unicode",
            "[tags]\n\"långsam\" = \"takes over a second\"\n",
            source,
            Some("tag(långsam)")
        ),
        Ok(strings(&["tests/test_a.py::test_slow"])),
        "a letter outside ASCII stands in a tag, in the table, on a test and in a term"
    );
}

#[test]
fn a_test_with_a_tag_that_the_table_does_not_hold_is_refused_and_the_others_run() {
    let source = r#"from purba import tag


# purba: suppress[foreign-decorator] no suppression lets a tag outside the table run
@tag("ntework")
def test_misspelled():
    pass


def test_plain():
    pass
"#;
    assert_eq!(
        run("ntework", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_plain",
            "tests/test_a.py::test_misspelled refused: \
             [tool.purba.tags] holds no tag \"ntework\"; did you mean \"network\"?",
            "tests/test_a.py unused: \
             line 4 suppresses foreign-decorator, which test_misspelled does not break"
        ])),
        "the error names the nearest registered tag, and no check names it, so the \
         suppression is unused"
    );
}

#[test]
fn a_tag_that_is_no_string_literal_is_refused() {
    let source = r#"import purba
from purba import tag

SLOW = "slow"


@tag(SLOW)
def test_name():
    pass


@purba.tag(SLOW)
def test_attribute():
    pass


@tag()
def test_empty():
    pass


@tag("slow", "network")
def test_two():
    pass


@tag(word="slow")
def test_keyword():
    pass


@tag(f"{SLOW}")
def test_format():
    pass


@tag(*load())
def test_star():
    pass


@tag
def test_bare():
    pass
"#;
    let such = |callee: &str| format!("; a tag is one string, such as @{callee}(\"slow\")");
    let line = |test: &str, read: &str, callee: &str| {
        format!(
            "tests/test_a.py::{test} refused: purba cannot read the tag {read}{}",
            such(callee)
        )
    };
    assert_eq!(
        run("literal", TWO, source, None),
        Ok(vec![
            line("test_name", "SLOW", "tag"),
            line("test_attribute", "SLOW", "purba.tag"),
            line("test_empty", "@tag()", "tag"),
            line("test_two", "\"slow\", \"network\"", "tag"),
            line("test_keyword", "word=\"slow\"", "tag"),
            line("test_format", "f\"{SLOW}\"", "tag"),
            line("test_star", "*load()", "tag"),
            line("test_bare", "@tag", "tag"),
        ]),
        "selection reads only a literal, and names the arguments as written, or the \
         decorator where it has none"
    );
}

#[test]
fn the_same_tag_twice_does_not_fit() {
    let source = r#"import purba
from purba import tag


@tag("slow")
@purba.tag("slow")
def test_twice():
    pass


@tag("slow")
@tag("network")
def test_two_tags():
    pass
"#;
    assert_eq!(
        run("twice", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_two_tags",
            "tests/test_a.py::test_twice refused: the tag \"slow\" stands twice on the test"
        ])),
        "two tags of one word do not fit, and two of two words fit"
    );
}

#[test]
fn a_tag_whose_import_is_gone_is_a_foreign_decorator() {
    let source = r#"@tag("slow")
def test_name():
    pass


@purba.tag("slow")
def test_attribute():
    pass
"#;
    assert_eq!(
        run("unimported", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_name refused: [foreign-decorator] the decorator tag is not \
             purba's; the file does not import it from purba",
            "tests/test_a.py::test_attribute refused: [foreign-decorator] the decorator \
             purba.tag is not purba's; the file does not import purba"
        ])),
        "the line names the import that the file lacks"
    );
}

#[test]
fn a_suppression_lets_a_tag_whose_import_is_gone_run() {
    let source = r#"# purba: suppress[foreign-decorator] the import moved to conftest
@tag("slow")
def test_name():
    pass
"#;
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("tag-suppressed");
    if root.exists() {
        fs::remove_dir_all(&root).expect("the test removes its old folder");
    }
    fs::create_dir_all(&root).expect("the test makes its folder");
    let file = root.join("test_a.py");
    fs::write(&file, source).expect("the test writes the module");
    let module = purba_parsing::parse(&file).expect("the module parses");
    let selected = purba_selection::select(
        &purba_config::FromRoot::under(&root, &file).expect("the file is under the root"),
        &purba_parsing::Facts::of(&module),
    );
    let test = selected
        .tests()
        .first()
        .expect("the suppression lets the test run");
    let warnings: Vec<(&str, &str)> = test
        .suppressed()
        .iter()
        .map(|warning| (warning.check.as_str(), warning.words.as_str()))
        .collect();
    assert_eq!(
        warnings,
        [(
            "foreign-decorator",
            "the decorator tag is not purba's; the file does not import it from purba"
        )],
        "the warning keeps the words of the refusal"
    );
}

#[test]
fn another_decorator_beside_a_tag_is_named_alone() {
    let source = r#"from purba import tag
from helpers import keep


@tag("slow")
@keep
def test_kept():
    pass
"#;
    assert_eq!(
        run("beside", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_kept refused: [foreign-decorator] the decorator keep is not \
             purba's, and purba cannot see what it does"
        ])),
        "the tag is purba's, and keep is not"
    );
}

#[test]
fn the_table_registers_each_tag_with_its_meaning() {
    assert!(
        tags("").is_ok_and(|tags| tags == Tags::default()),
        "a project's file with no table registers no tag"
    );
    assert!(
        tags("[tags]\n\"långsam\" = \"takes over a second\"\nio_2-x = \"reads a file\"\n").is_ok(),
        "a tag holds letters, digits, _ and -, and TOML takes a key outside ASCII only in quotes"
    );
    assert_eq!(
        tags("tags = 1\n"),
        Err(strings(&[
            "tags under [tool.purba] is a number; write a table, such as [tool.purba.tags]"
        ])),
        "the value is a table"
    );
    assert_eq!(
        tags("[tags]\n\"a.b\" = \"x\"\nslow = 1\nfast = \"\"\nquick = \"  \"\n"),
        Err(strings(&[
            "a.b under [tool.purba.tags] is no tag",
            "the tag \"fast\" in [tool.purba.tags] has no meaning",
            "the tag \"quick\" in [tool.purba.tags] has no meaning",
            "slow under [tool.purba.tags] is a number; write its meaning in a string, \
             such as slow = \"takes over a second\"",
        ])),
        "each error of the table, by key"
    );
}
