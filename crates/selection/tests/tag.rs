use std::fs;
use std::path::PathBuf;

use purba_config::Project;
use purba_selection::{Dials, PLATFORM, Platform, Stop, TAGS, Tags};

/// `[tool.purba.tags]` with `slow`.
const SLOW: &str = "[tags]\nslow = \"takes over a second\"\n";

/// `[tool.purba.tags]` with `slow` and `network`.
const TWO: &str = "[tags]\nslow = \"takes over a second\"\nnetwork = \"reaches the network\"\n";

/// `[tool.purba.tags]` with `slow`, `network` and `flaky`.
const THREE: &str = "[tags]\nslow = \"takes over a second\"\nnetwork = \"reaches the network\"\n\
                     flaky = \"fails at times\"\n";

/// The words of a `# purba:` comment that reads as no tag, no known failure, no
/// time limit and no suppression, at `line`.
fn unread(line: usize) -> String {
    format!(
        "line {line} is a purba comment that reads as no tag, no known failure, no time \
         limit and no suppression; a tag reads # purba: tag[<word>], a known failure \
         # purba: known_failure[<reason>], a time limit # purba: timeout[<number> s], and a \
         suppression # purba: suppress[<check>] <reason>"
    )
}

/// The tags that the table under `[tool.purba]`, as `text`, registers, or the
/// words of each error.
fn tags(text: &str) -> Result<Tags, Vec<String>> {
    let table: toml::Table = text.parse().expect("the test writes TOML");
    Project::new(table)
        .resolve(&TAGS)
        .map(|resolved| resolved.value)
}

/// What a run of `query` makes of a project whose test files, each under
/// `tests/` by its name, hold their sources, under the tags of `declared`.
/// For each file that parses, in the order of the paths: the id of each test
/// that selection hands on, then for each one that it refuses, its id and its
/// words, joined by ` refused: `, then the fault of the module, after
/// ` fault: `. Then the words of each unused suppression after ` unused: `,
/// and of each tag that the table holds and no test carries after `table: `.
/// Or the words of the error that stops the run.
fn run_files(
    name: &str,
    declared: &str,
    files: &[(&str, &str)],
    query: Option<&str>,
) -> Result<Vec<String>, String> {
    run_on(name, declared, &Platform::default(), files, query)
}

/// [`run_files`], on a system whose query under `[tool.purba.platform]` is
/// `platform`.
fn run_on(
    name: &str,
    declared: &str,
    platform: &Platform,
    files: &[(&str, &str)],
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
    for (file, source) in files {
        fs::write(root.join("tests").join(file), source).expect("the test writes the module");
    }
    let tags = tags(declared).expect("the table is taken");
    let query = query.map(|text| purba_selection::query(text).expect("the query parses"));
    let mut reached = purba_selection::reach(
        &root,
        query.as_ref(),
        &Dials {
            platform: platform.clone(),
            tags,
            ..Dials::default()
        },
    )
    .map_err(|stop| match stop {
        Stop::Unnamed(unnamed) => unnamed.to_string(),
        stop => panic!("only a term of a query stops this run: {stop:?}"),
    })?;
    let mut lines = Vec::new();
    for path in reached.files().files.clone() {
        let Ok(module) = purba_parsing::parse(&path.at(&root)) else {
            continue;
        };
        let selected = reached.select(&path, &purba_parsing::Facts::of(&module));
        lines.extend(selected.tests().iter().map(ToString::to_string));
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
    reached.check().map_err(|unnamed| unnamed.to_string())?;
    lines.extend(
        reached
            .unused()
            .iter()
            .map(|(path, error)| format!("{} unused: {error}", path.display())),
    );
    lines.extend(
        reached
            .unused_tags()
            .iter()
            .map(|error| format!("table: {error}")),
    );
    Ok(lines)
}

/// [`run_files`] of one test file, `tests/test_a.py`, that holds `source`.
fn run(
    name: &str,
    declared: &str,
    source: &str,
    query: Option<&str>,
) -> Result<Vec<String>, String> {
    run_files(name, declared, &[("test_a.py", source)], query)
}

fn strings(each: &[&str]) -> Vec<String> {
    each.iter().map(|&one| one.to_owned()).collect()
}

/// A test that carries `slow` above its `def`, one that carries it above a
/// decorator and among its suppressions, one that carries `network`, and one
/// with no tag.
const CARRIED: &str = r"import functools


# purba: tag[slow]
def test_slow():
    pass


# purba: tag[slow]
# purba: suppress[foreign-decorator] the cache keeps the result of the test
@functools.cache
def test_cached():
    pass


# purba: tag[network]
def test_net():
    pass


def test_plain():
    pass
";

#[test]
fn a_tag_comment_above_a_def_or_its_decorator_picks_its_test() {
    assert_eq!(
        run("carried", TWO, CARRIED, Some("tag(slow)")),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_cached"
        ])),
        "a tag comment carries its tag above the def, and above a decorator among the \
         suppressions"
    );
    assert_eq!(
        run("carried-all", TWO, CARRIED, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_cached",
            "tests/test_a.py::test_net",
            "tests/test_a.py::test_plain"
        ])),
        "a registered tag refuses no test, and each registered tag is carried"
    );
}

#[test]
fn a_test_carries_several_tags_by_several_comments() {
    let source = r"# purba: tag[slow]
# purba: tag[network]
def test_both():
    pass


# purba: tag[slow]
def test_slow():
    pass


def test_plain():
    pass
";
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
fn a_term_of_a_tag_that_the_table_does_not_hold_names_the_nearest() {
    assert_eq!(
        run("slwo", TWO, CARRIED, Some("tag(slwo)")),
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
            CARRIED,
            Some("tag(slwo) | tests/absent.py")
        ),
        Err("[tool.purba.tags] holds no tag \"slwo\"; did you mean \"slow\"?".to_owned()),
        "the first term in the order of the text stops the run"
    );
    assert_eq!(
        run(
            "first-id",
            TWO,
            CARRIED,
            Some("tests/absent.py | tag(slwo)")
        ),
        Err("tests/absent.py names no test; the nearest is tests/test_a.py".to_owned()),
        "an id before the tag stops the run first"
    );
}

#[test]
fn a_test_with_a_tag_that_the_table_does_not_hold_is_refused_and_the_others_run() {
    let source = r"# purba: tag[slow]
def test_slow():
    pass


# purba: tag[network]
def test_net():
    pass


# purba: tag[ntework]
def test_misspelled():
    pass


# purba: tag[a.b]
def test_dot():
    pass
";
    assert_eq!(
        run("ntework", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_net",
            "tests/test_a.py::test_misspelled refused: \
             [tool.purba.tags] holds no tag \"ntework\"; did you mean \"network\"?",
            "tests/test_a.py::test_dot refused: \
             [tool.purba.tags] holds no tag \"a.b\""
        ])),
        "the comment reads any word, the table decides which words a test may carry, and a \
         word near no tag names none"
    );
}

#[test]
fn a_tag_as_near_two_registered_tags_names_each() {
    let source = r"# purba: tag[sow]
def test_tied():
    pass
";
    assert_eq!(
        run(
            "tied",
            "[tags]\nslow = \"takes over a second\"\nshow = \"prints what it shows\"\n",
            source,
            None
        ),
        Ok(strings(&[
            "tests/test_a.py::test_tied refused: \
             [tool.purba.tags] holds no tag \"sow\"; did you mean \"show\" or \"slow\"?",
            "table: no test carries the tag \"show\" of [tool.purba.tags]",
            "table: no test carries the tag \"slow\" of [tool.purba.tags]",
        ])),
        "each tag one edit away, each quoted, in the order of the table, which sorts; \
         the refused test carries neither"
    );
}

#[test]
fn a_tag_holds_letters_outside_ascii() {
    let source = r"# purba: tag[långsam]
def test_slow():
    pass


def test_plain():
    pass
";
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
fn the_same_tag_twice_is_refused() {
    let source = r"# purba: tag[slow]
# purba: tag[slow]
def test_twice():
    pass


# purba: tag[slow]
# purba: tag[network]
def test_two_tags():
    pass
";
    assert_eq!(
        run("twice", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_two_tags",
            "tests/test_a.py::test_twice refused: the tag \"slow\" stands twice on the test"
        ])),
        "one word twice is refused, and two words on one test are not"
    );
}

#[test]
fn a_tag_above_each_def_of_a_test_defined_twice_counts_once() {
    let source = r"# purba: tag[slow]
def test_twice():
    pass


# purba: tag[slow]
# purba: tag[network]
def test_twice():
    pass
";
    assert_eq!(
        run("twice_defined", TWO, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_twice refused: [name-bound-again] line 8 binds test_twice \
             again, and purba cannot see what the name then holds"
        ])),
        "slow above each def is no tag twice, and network above the second def still counts"
    );
}

#[test]
fn the_same_tag_twice_above_a_later_def_of_a_test_defined_twice_refuses_the_test() {
    let source = r"# purba: tag[slow]
def test_twice():
    pass


# purba: tag[slow]
# purba: tag[slow]
def test_twice():
    pass
";
    assert_eq!(
        run("twice_above_one", SLOW, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_twice refused: [name-bound-again] line 8 binds test_twice \
             again, and purba cannot see what the name then holds; the tag \"slow\" stands twice \
             on the test"
        ])),
        "a word twice above one def is a fault, though an earlier def carries it too"
    );
}

#[test]
fn a_tag_comment_that_reads_as_no_tag_refuses_its_test() {
    let source = r"# purba: tag[slow]
def test_slow():
    pass


# purba: tag[]
def test_empty():
    pass


# purba: tag[slow] and more
def test_after():
    pass


# purba: tag(slow)
def test_parenthesis():
    pass
";
    assert_eq!(
        run("unread", SLOW, source, None),
        Ok(vec![
            "tests/test_a.py::test_slow".to_owned(),
            format!("tests/test_a.py::test_empty refused: {}", unread(6)),
            format!("tests/test_a.py::test_after refused: {}", unread(11)),
            format!("tests/test_a.py::test_parenthesis refused: {}", unread(16)),
        ]),
        "a tag holds one word in brackets, and nothing after them"
    );
}

#[test]
fn a_tag_comment_above_no_test_blocks_the_module() {
    let blank = r"# purba: tag[slow]

def test_slow():
    pass
";
    assert_eq!(
        run("blank", SLOW, blank, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py fault: line 1 tags above no test",
            "table: no test carries the tag \"slow\" of [tool.purba.tags]"
        ])),
        "a blank line leaves the comment above no test, so the module's fault blocks each \
         test, and the test carries no tag"
    );
    let helper = r"# purba: tag[slow]
def test_slow():
    pass


# purba: tag[slow]
def helper():
    pass
";
    assert_eq!(
        run("helper", SLOW, helper, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py fault: line 6 tags above helper, which is no test"
        ])),
        "a tag above a function that is no test is a fault of the module"
    );
    let sites = r"import functools


def test_body():
    # purba: tag[slow]
    pass


def test_trailing():
    pass  # purba: tag[slow]


# purba: suppress[foreign-decorator] the cache keeps the result of the test
@functools.cache
# purba: tag[slow]
def test_between():
    pass
";
    assert_eq!(
        run("sites", SLOW, sites, None),
        Ok(strings(&[
            "tests/test_a.py::test_body",
            "tests/test_a.py::test_trailing",
            "tests/test_a.py::test_between",
            "tests/test_a.py fault: line 5 tags above no test; line 10 tags above no test; \
             line 15 tags above no test",
            "table: no test carries the tag \"slow\" of [tool.purba.tags]"
        ])),
        "a tag in a body, after code, or between a decorator and its def stands above no test"
    );
}

#[test]
fn a_prefix_near_purba_refuses_its_test() {
    let source = r"# purba: tag[slow]
def test_slow():
    pass


# pruba: tag[slow]
def test_swapped():
    pass


# Purba: tag[slow]
def test_capital():
    pass


# purba tag[slow]
def test_no_colon():
    pass


# pruba: suppress[foreign-decorator] the cache keeps the result of the test
def test_suppression():
    pass


# Purba runs each test of this file
def test_prose():
    pass


# purbo: tag[slow]
def test_changed():
    pass


# purrba: tag[slow]
def test_added():
    pass


# porbo: tag[slow]
def test_two_edits():
    pass
";
    assert_eq!(
        run("near", SLOW, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_prose",
            "tests/test_a.py::test_swapped refused: \
             line 6 starts # pruba:; did you mean # purba: tag[slow]?",
            "tests/test_a.py::test_capital refused: \
             line 11 starts # Purba:; did you mean # purba: tag[slow]?",
            "tests/test_a.py::test_no_colon refused: \
             line 16 starts # purba; did you mean # purba: tag[slow]?",
            "tests/test_a.py::test_suppression refused: \
             line 21 starts # pruba:; did you mean \
             # purba: suppress[foreign-decorator] the cache keeps the result of the test?",
            "tests/test_a.py::test_changed refused: \
             line 31 starts # purbo:; did you mean # purba: tag[slow]?",
            "tests/test_a.py::test_added refused: \
             line 36 starts # purrba:; did you mean # purba: tag[slow]?",
            "tests/test_a.py::test_two_edits refused: \
             line 41 starts # porbo:; did you mean # purba: tag[slow]?"
        ])),
        "a prefix within two edits of purba:, a third of its six letters, case aside, before a \
         tag or a suppression is refused; a comment of words is not"
    );
    let module = r"# pruba: tag[slow]

# purba: tag[slow]
def test_slow():
    pass
";
    assert_eq!(
        run("near-module", SLOW, module, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py fault: \
             line 1 starts # pruba:; did you mean # purba: tag[slow]?"
        ])),
        "a near prefix above no test is a fault of the module"
    );
}

#[test]
fn a_prefix_far_from_purba_drops_its_comment_in_silence() {
    let source = r"# porb: tag[slow]
def test_far():
    pass
";
    assert_eq!(
        run("far", SLOW, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_far",
            "table: no test carries the tag \"slow\" of [tool.purba.tags]"
        ])),
        "porb: is two edits from purba:, past a third of its five characters, so purba reads no tag"
    );
}

#[test]
fn a_fault_shows_only_on_a_test_that_the_query_picks() {
    let source = r"# purba: tag[slow]
def test_slow():
    pass


# purba: tag[slwo]
def test_misspelled():
    pass


# pruba: tag[slow]
def test_prefix():
    pass


# purba: tag[slow]
# purba: tag[slwo]
def test_faulty():
    pass
";
    assert_eq!(
        run("unpicked", SLOW, source, Some("tag(slow)")),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_faulty refused: \
             [tool.purba.tags] holds no tag \"slwo\"; did you mean \"slow\"?"
        ])),
        "a test that the query does not pick shows no fault, as a suppression's fault does \
         not, and a test that it picks shows each fault"
    );
    assert_eq!(
        run("picked", SLOW, source, None),
        Ok(strings(&[
            "tests/test_a.py::test_slow",
            "tests/test_a.py::test_misspelled refused: \
             [tool.purba.tags] holds no tag \"slwo\"; did you mean \"slow\"?",
            "tests/test_a.py::test_prefix refused: \
             line 11 starts # pruba:; did you mean # purba: tag[slow]?",
            "tests/test_a.py::test_faulty refused: \
             [tool.purba.tags] holds no tag \"slwo\"; did you mean \"slow\"?"
        ])),
        "a run that picks each test shows each fault"
    );
}

#[test]
fn a_registered_tag_that_no_test_carries_is_an_error_of_a_run_that_reads_each_test_file() {
    let a = "# purba: tag[slow]\ndef test_a():\n    pass\n";
    let b = "def test_b():\n    pass\n";
    let unused = "table: no test carries the tag \"network\" of [tool.purba.tags]";
    assert_eq!(
        run_files("unused", THREE, &[("test_a.py", a), ("test_b.py", b)], None),
        Ok(strings(&[
            "tests/test_a.py::test_a",
            "tests/test_b.py::test_b",
            "table: no test carries the tag \"flaky\" of [tool.purba.tags]",
            unused
        ])),
        "a run of each test file judges the table, and names each unused tag, by its name"
    );
    assert_eq!(
        run_files(
            "unused-tag",
            TWO,
            &[("test_a.py", a), ("test_b.py", b)],
            Some("tag(network)")
        ),
        Ok(strings(&[unused])),
        "a term of a tag reaches each test file, so its run judges the table too"
    );
    assert_eq!(
        run_files(
            "unused-one",
            TWO,
            &[("test_a.py", a), ("test_b.py", b)],
            Some("tests/test_a.py")
        ),
        Ok(strings(&["tests/test_a.py::test_a"])),
        "a run that reads one file leaves the table unjudged"
    );
    assert_eq!(
        run_files(
            "unused-broken",
            TWO,
            &[("test_a.py", a), ("test_b.py", "def (:\n")],
            None
        ),
        Ok(strings(&["tests/test_a.py::test_a"])),
        "a test file that does not parse leaves the table unjudged"
    );
    let platform = Project::new(
        format!(
            "[platform]\n{} = \"!path(tests/test_b.py)\"\n",
            std::env::consts::OS
        )
        .parse::<toml::Table>()
        .expect("the test writes TOML"),
    )
    .resolve(&PLATFORM)
    .expect("the platform is taken")
    .value;
    assert_eq!(
        run_on(
            "unused-platform",
            TWO,
            &platform,
            &[("test_a.py", a), ("test_b.py", b)],
            None
        ),
        Ok(strings(&["tests/test_a.py::test_a"])),
        "a platform that leaves a test file out leaves the table unjudged"
    );
    let refused = "# purba: tag[network]\ndef test_wait():\n    yield\n";
    assert_eq!(
        run_files(
            "unused-refused",
            THREE,
            &[("test_a.py", a), ("test_b.py", refused)],
            None
        ),
        Ok(strings(&[
            "tests/test_a.py::test_a",
            "tests/test_b.py::test_wait refused: the test is a generator, \
             and purba does not iterate it",
            "table: no test carries the tag \"flaky\" of [tool.purba.tags]"
        ])),
        "a test that selection refuses still carries its tag, in a run that judges the table"
    );
}

#[test]
fn the_table_registers_each_tag_with_its_meaning() {
    assert!(
        tags("").is_ok_and(|tags| tags == Tags::default()),
        "a project's file with no table registers no tag"
    );
    assert_eq!(
        run(
            "keys",
            "[tags]\n\"långsam\" = \"takes over a second\"\nio_2-x = \"reads a file\"\n",
            "# purba: tag[io_2-x]\n# purba: tag[långsam]\ndef test_io():\n    pass\n",
            Some("tag(io_2-x) & tag(långsam)")
        ),
        Ok(strings(&["tests/test_a.py::test_io"])),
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
