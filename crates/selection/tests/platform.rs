use std::fs;
use std::path::{Path, PathBuf};

use purba_config::Project;
use purba_selection::{Dials, PLATFORM, Platform, QUERIES, Reached, Stop};

/// The system that runs the test, as a key of `[tool.purba.platform]`.
const THIS: &str = std::env::consts::OS;

/// The other key of `[tool.purba.platform]`.
const OTHER: &str = if matches!(THIS.as_bytes(), b"macos") {
    "linux"
} else {
    "macos"
};

/// The platform that the table under `[tool.purba]`, as `text`, declares.
fn platform(text: &str) -> Result<Platform, Vec<String>> {
    let table: toml::Table = text.parse().expect("the test writes TOML");
    Project::new(table)
        .resolve(&PLATFORM)
        .map(|resolved| resolved.value)
}

/// The words of the table under `[tool.purba.platform]` that holds `query`
/// under `key`.
fn table(key: &str, query: &str) -> String {
    format!("[platform]\n{key} = \"{query}\"\n")
}

/// A project at a new, empty folder for the test `name`, by its canonical
/// path: `tests/test_a.py` and `tests/other_system/test_o.py`, each with one
/// test.
fn project(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("platform")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("the test removes its old folder");
    }
    fs::create_dir_all(root.join(".git")).expect("the test makes its folder and .git");
    fs::create_dir_all(root.join("tests/other_system")).expect("the test makes the folders");
    fs::write(root.join("tests/test_a.py"), "def test_add():\n    pass\n")
        .expect("the test writes the module");
    fs::write(
        root.join("tests/other_system/test_o.py"),
        "def test_o():\n    pass\n",
    )
    .expect("the test writes the module");
    root.canonicalize()
        .expect("the folder has a canonical path")
}

/// The system and the count of the files that its query left out, if any, and
/// the test files that stay.
type Left = (Option<(&'static str, usize)>, Vec<String>);

/// What the platform of `declared` leaves out of the run of `query` in the
/// project `name`, or the words of each error.
fn left_out(name: &str, declared: &str, query: Option<&str>) -> Result<Left, Vec<String>> {
    let root = project(name);
    let platform = platform(declared)?;
    let reached = reach(&root, query, &platform)?;
    let kept = reached
        .files()
        .files
        .iter()
        .map(|file| file.display().to_string())
        .collect();
    Ok((reached.left_out(), kept))
}

/// Stage one for the query `text` in `root`, less what `platform` leaves out,
/// or the words of each error of the platform's query.
fn reach(root: &Path, text: Option<&str>, platform: &Platform) -> Result<Reached, Vec<String>> {
    let query = text.map(|text| purba_selection::query(text).expect("the query parses"));
    match purba_selection::reach(
        root,
        query.as_ref(),
        &Dials {
            platform: platform.clone(),
            ..Dials::default()
        },
    ) {
        Ok(reached) => Ok(reached),
        Err(Stop::Platform(words)) => Err(words),
        Err(stop) => panic!("each term of the query names a file: {stop:?}"),
    }
}

#[test]
fn with_no_table_the_platform_leaves_out_no_file() {
    assert_eq!(
        left_out("no-table", "", None),
        Ok((
            None,
            vec![
                "tests/other_system/test_o.py".to_owned(),
                "tests/test_a.py".to_owned()
            ]
        )),
        "a project with no [tool.purba.platform] runs each test file"
    );
}

#[test]
fn the_query_of_this_system_leaves_out_each_file_it_does_not_name() {
    assert_eq!(
        left_out(
            "this-system",
            &table(THIS, "!path(tests/other_system/**)"),
            None
        ),
        Ok((Some((THIS, 1)), vec!["tests/test_a.py".to_owned()])),
        "the query of the running system keeps only the files that it names"
    );
}

#[test]
fn the_query_of_the_other_system_leaves_out_no_file_here() {
    assert_eq!(
        left_out(
            "other-system",
            &table(OTHER, "!path(tests/other_system/**)"),
            None
        ),
        Ok((
            None,
            vec![
                "tests/other_system/test_o.py".to_owned(),
                "tests/test_a.py".to_owned()
            ]
        )),
        "a system with no key leaves out no file"
    );
}

#[test]
fn the_count_holds_only_the_files_that_the_query_of_the_run_reaches() {
    assert_eq!(
        left_out(
            "reached-only",
            &table(THIS, "!path(tests/other_system/**)"),
            Some("tests/test_a.py")
        ),
        Ok((None, vec!["tests/test_a.py".to_owned()])),
        "a file that the query of the run does not reach is not counted as left out"
    );
}

#[test]
fn a_term_of_either_system_that_names_nothing_is_refused() {
    let declared = format!(
        "[platform]\n{THIS} = \"!path(tests/othr_system/**)\"\n{OTHER} = \"tests/test_b.py\"\n"
    );
    let mut words = vec![
        format!(
            "{THIS} under [tool.purba.platform]: path(tests/othr_system/**) names no test file; \
             the nearest is tests/other_system/test_o.py or tests/test_a.py"
        ),
        format!(
            "{OTHER} under [tool.purba.platform]: tests/test_b.py names no test; \
             the nearest is tests/test_a.py"
        ),
    ];
    words.sort();
    assert_eq!(
        left_out("names-nothing", &declared, None),
        Err(words),
        "each run checks the query of each system against the files that stage one found"
    );
}

#[test]
fn a_bare_word_of_a_platform_names_no_alias_of_the_project() {
    let root = project("bare-word");
    let platform = platform(&table(THIS, "fsat")).expect("the table is taken");
    let table: toml::Table = "[queries]\nfast = \"name(f)\"\n"
        .parse()
        .expect("the test writes TOML");
    let aliases = Project::new(table)
        .resolve(&QUERIES)
        .expect("the alias is taken")
        .value;
    let dials = Dials {
        aliases,
        platform,
        ..Dials::default()
    };
    assert_eq!(
        purba_selection::reach(&root, None, &dials).err(),
        Some(Stop::Platform(vec![format!(
            "{THIS} under [tool.purba.platform]: fsat names no test; the nearest is tests"
        )])),
        "a platform's query expands no alias, so its bare word names none"
    );
}

#[test]
fn a_value_that_is_no_table_or_no_string_is_refused() {
    assert_eq!(
        platform("platform = \"linux\"").map(|_| ()),
        Err(vec![
            "platform under [tool.purba] is a string; write a table, such as [tool.purba.platform]"
                .to_owned()
        ]),
        "the platform sits in a table"
    );
    assert_eq!(
        platform("[platform]\nlinux = 1\n").map(|_| ()),
        Err(vec![
            "linux under [tool.purba.platform] is a number; write a query in a string, \
             such as linux = \"!path(tests/macos/**)\""
                .to_owned()
        ]),
        "each system holds a query in a string"
    );
}

#[test]
fn a_key_that_names_no_system_names_the_nearest() {
    assert_eq!(
        platform(&table("linx", "!path(tests/macos/**)")).map(|_| ()),
        Err(vec![
            "linx under [tool.purba.platform] is no system; the nearest is linux".to_owned()
        ]),
        "the keys are linux and macos"
    );
    assert_eq!(
        platform(&table("macox", "!path(tests/linux/**)")).map(|_| ()),
        Err(vec![
            "macox under [tool.purba.platform] is no system; the nearest is macos".to_owned()
        ]),
        "the error names the key nearest to the one written"
    );
}

#[test]
fn a_key_far_from_each_system_names_none() {
    assert_eq!(
        platform(&table("windows", "!path(tests/linux/**)")).map(|_| ()),
        Err(vec![
            "windows under [tool.purba.platform] is no system".to_owned()
        ]),
        "windows is more than two edits, a third of its seven letters, from linux and from macos"
    );
}

#[test]
fn an_empty_query_is_refused() {
    assert_eq!(
        platform(&table(OTHER, "")).map(|_| ()),
        Err(vec![format!(
            "{OTHER} under [tool.purba.platform] is no query: \
             column 1: expected an id, name(, path(, tag(, @, ! or ("
        )]),
        "an empty value names no file, so it is no query"
    );
}

#[test]
fn an_id_of_a_file_or_a_folder_leaves_out_what_it_names() {
    for id in ["tests/other_system/test_o.py", "tests/other_system"] {
        assert_eq!(
            left_out(
                &format!("id-{}", id.len()),
                &table(THIS, &format!("!{id}")),
                None
            ),
            Ok((Some((THIS, 1)), vec!["tests/test_a.py".to_owned()])),
            "!{id} leaves out the file under it"
        );
    }
}

#[test]
fn a_name_that_only_a_left_out_file_holds_names_nothing() {
    let root = project("left-out-name");
    let platform =
        platform(&table(THIS, "!path(tests/other_system/**)")).expect("the table is taken");
    let mut reached = reach(&root, Some("name(test_o)"), &platform)
        .expect("each term of the platform's query names a file");
    for path in reached.files().files.clone() {
        let module = purba_parsing::parse(&path.at(&root)).expect("the module parses");
        reached.select(&path, &purba_parsing::Facts::of(&module));
    }
    assert_eq!(
        reached.check().map_err(|unnamed| unnamed.to_string()),
        Err("name(test_o) names no test; the nearest name is test_add; \
             the query reaches 1 of 2 test files"
            .to_owned()),
        "stage two never reads a file that the platform leaves out"
    );
}

#[test]
fn a_query_that_does_not_parse_is_refused_under_either_key() {
    assert_eq!(
        platform(&table(OTHER, "!path(tests/linux/**")).map(|_| ()),
        Err(vec![format!(
            "{OTHER} under [tool.purba.platform] is no query: column 21: expected )"
        )]),
        "purba reads the key of the other system too"
    );
}

#[test]
fn a_term_that_picks_tests_is_refused() {
    assert_eq!(
        platform(concat!(
            "[platform]\n",
            "linux = \"name(add) | tests/test_a.py::test_add\"\n",
            "macos = \"fast(tests)\"\n",
        ))
        .map(|_| ()),
        Err(vec![
            "linux under [tool.purba.platform] holds name(add); \
             a platform's query takes ids of files and path("
                .to_owned(),
            "linux under [tool.purba.platform] holds tests/test_a.py::test_add; \
             a platform's query takes ids of files and path("
                .to_owned(),
            "macos under [tool.purba.platform] holds fast(; \
             a platform's query takes ids of files and path("
                .to_owned(),
        ]),
        "a platform leaves out files, so each term that picks a test inside a file is refused"
    );
}

#[test]
fn a_tag_is_refused() {
    assert_eq!(
        platform(&table(OTHER, "!tag(slow)")).map(|_| ()),
        Err(vec![format!(
            "{OTHER} under [tool.purba.platform] holds tag(slow); \
             a platform's query takes ids of files and path("
        )]),
        "a tag picks tests inside a file, so a platform's query refuses it"
    );
}

#[test]
fn a_term_that_picks_tests_is_refused_under_a_not_or_an_and() {
    assert_eq!(
        platform(concat!(
            "[platform]\n",
            "linux = \"!name(slow)\"\n",
            "macos = \"path(tests/**) & !tests/test_a.py::test_add\"\n",
        ))
        .map(|_| ()),
        Err(vec![
            "linux under [tool.purba.platform] holds name(slow); \
             a platform's query takes ids of files and path("
                .to_owned(),
            "macos under [tool.purba.platform] holds tests/test_a.py::test_add; \
             a platform's query takes ids of files and path("
                .to_owned(),
        ]),
        "the check reads each term under a ! and under an &"
    );
}

#[test]
fn an_at_term_is_refused() {
    assert_eq!(
        platform(&table("linux", "@.purba/failed.q")).map(|_| ()),
        Err(vec![
            "linux under [tool.purba.platform] holds @.purba/failed.q; \
             a platform's query takes ids of files and path("
                .to_owned()
        ]),
        "the query of a file can name any test, so a platform's query takes no @"
    );
}

#[cfg(unix)]
#[test]
fn a_folder_that_the_platform_leaves_out_is_not_named_as_unread() {
    use std::os::unix::fs::PermissionsExt;

    let root = project("unread");
    let secret = root.join("tests/other_system/secret");
    fs::create_dir_all(&secret).expect("the test makes the folder");
    fs::write(secret.join("test_s.py"), "def test_s():\n    pass\n")
        .expect("the test writes the module");
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o000))
        .expect("the test takes the folder's permissions");
    // A user that reads a folder with no permission, such as root, reads it.
    let readable = fs::read_dir(&secret).is_ok();
    let found =
        reach(&root, None, &Platform::default()).map(|reached| reached.files().unread.len());
    let platform = platform(&table(THIS, "tests/test_a.py")).expect("the table is taken");
    let left = reach(&root, None, &platform)
        .map(|reached| (reached.left_out(), reached.files().unread.len()));
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o700))
        .expect("the test gives the folder's permissions back");
    if readable {
        return;
    }
    assert_eq!(found, Ok(1), "stage one cannot read the folder");
    assert_eq!(
        left,
        Ok((Some((THIS, 1)), 0)),
        "a folder under no file that the query of this system names is not read"
    );
}

#[test]
fn reach_stops_at_the_expansion_then_an_id_then_the_platform() {
    let root = project("stops");
    let platform = platform(&table(THIS, "tests/absent.py")).expect("the table is taken");
    let stop = |text: Option<&str>| {
        let query = text.map(|text| purba_selection::query(text).expect("the query parses"));
        purba_selection::reach(
            &root,
            query.as_ref(),
            &Dials {
                platform: platform.clone(),
                ..Dials::default()
            },
        )
        .err()
    };
    let stopped = stop(Some("@absent.q | tests/absent.py"));
    assert!(
        matches!(stopped, Some(Stop::Query(_))),
        "a file of @ that cannot be read stops the call before the id beside it: {stopped:?}"
    );
    let stopped = stop(Some("tests/absent.py"));
    assert!(
        matches!(stopped, Some(Stop::Unnamed(_))),
        "an id whose path names no test file stops the call before the platform's query: \
         {stopped:?}"
    );
    let stopped = stop(None);
    assert!(
        matches!(stopped, Some(Stop::Platform(_))),
        "with no query, the platform's term that names nothing stops the call: {stopped:?}"
    );
}
