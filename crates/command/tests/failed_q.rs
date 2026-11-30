use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use purba_command::Error;
use purba_selection::Unnamed;

/// A test that passes and a test that fails, in `tests/test_a.py`.
const ONE_FAILS: &str = concat!(
    "def test_add():\n",
    "    assert 1 + 1 == 2\n",
    "\n",
    "def test_sub():\n",
    "    assert 2 - 1 == 2\n",
);

/// A test that passes, in `tests/test_a.py`.
const PASSES: &str = "def test_add():\n    assert 1 + 1 == 2\n";

/// The empty folder `name` under the folder of these tests. It starts with no
/// file of an earlier run.
fn folder(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("failed_q")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("the test removes its earlier folder");
    }
    fs::create_dir_all(&root).expect("the test makes its folder");
    root
}

/// Writes each of `files` under `root`, as its path from the root and its text.
fn write(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let at = root.join(path);
        fs::create_dir_all(at.parent().expect("a file has a folder"))
            .expect("the test makes the folder of the file");
        fs::write(at, text).expect("the test writes the file");
    }
}

/// The root of a project of its own under `name`, whose `pyproject.toml` holds
/// `[tool.purba]`, with each of `files`.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = folder(name);
    write(&root, &[("pyproject.toml", "[tool.purba]\n")]);
    write(&root, files);
    root
}

/// Runs purba with `query`, if any, from `folder`, with `variables` set. Gives
/// what `run_with` returned, and stdout.
fn run_set(
    folder: &Path,
    query: Option<&str>,
    variables: &[(OsString, OsString)],
) -> (Result<u8, Error>, String) {
    let mut argv = vec!["purba".to_owned()];
    argv.extend(query.map(str::to_owned));
    let mut out = Vec::new();
    let result = purba_command::run_with(
        &argv,
        folder,
        variables,
        Ok(&mut out),
        purba_assertion::rewrite,
    );
    (
        result,
        String::from_utf8(out).expect("reporting writes UTF-8"),
    )
}

fn run(folder: &Path, query: Option<&str>) -> (Result<u8, Error>, String) {
    run_set(folder, query, &[])
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// What command writes to `.purba/failed.q` for `ids`: query's text of them, on
/// one line.
fn line_of(ids: &[&str]) -> String {
    let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
    format!("{}\n", purba_selection::any_of(&ids))
}

/// Whether the last line of `stdout` names the file of the failures. Its words
/// are reporting's, so a test of command reads only the path that command
/// hands it.
fn names_the_file(stdout: &str) -> bool {
    stdout
        .lines()
        .last()
        .is_some_and(|line| line.ends_with(".purba/failed.q"))
}

/// Each line of `stdout` that names a test or a module under `tests/`.
fn subjects(stdout: &str) -> Vec<&str> {
    stdout
        .lines()
        .filter(|line| line.starts_with("tests/"))
        .collect()
}

#[test]
fn a_run_with_a_failure_writes_its_id_to_purba_failed_q_and_names_the_file_last() {
    let root = project("written", &[("tests/test_a.py", ONE_FAILS)]);
    let (result, stdout) = run(&root, None);
    assert!(matches!(result, Ok(1)), "a failed case exits 1: {result:?}");
    assert!(
        names_the_file(&stdout),
        "the last line names the file: {stdout}"
    );
    assert_eq!(
        read(&root.join(".purba/failed.q")),
        line_of(&["tests/test_a.py::test_sub"]),
        "the file holds the id of the test that failed, from the root"
    );
    assert_eq!(
        read(&root.join(".purba/.gitignore")),
        "*\n",
        "git ignores each file of .purba/"
    );
    write(&root, &[(".purba/.gitignore", "x\n")]);
    let (again, _) = run(&root, None);
    assert!(matches!(again, Ok(1)), "the test fails again: {again:?}");
    assert_eq!(
        read(&root.join(".purba/.gitignore")),
        "*\n",
        "each run that writes the file writes .gitignore again"
    );
}

#[test]
fn the_file_holds_the_ids_of_each_failure_in_the_order_of_their_lines() {
    let three = concat!(
        "class TestGroup:\n",
        "    def test_in_class(self):\n",
        "        assert 1 == 1\n",
        "\n",
        "def test_two():\n",
        "    raise KeyError('k')\n",
        "\n",
        "def test_one():\n",
        "    assert 1 == 2\n",
    );
    let root = project("joined", &[("tests/test_b.py", three)]);
    let (result, stdout) = run(&root, None);
    assert!(matches!(result, Ok(1)), "a failed case exits 1: {result:?}");
    assert_eq!(
        read(&root.join(".purba/failed.q")),
        line_of(&[
            "tests/test_b.py::TestGroup::test_in_class",
            "tests/test_b.py::test_two",
            "tests/test_b.py::test_one",
        ]),
        "the refused test, whose line prints before the run, then the raised case and the \
         failed case, in the order of their lines and not sorted: {stdout}"
    );
}

#[test]
fn the_rerun_runs_only_the_tests_that_the_file_names_from_a_folder_inside_the_project() {
    let root = project("rerun", &[("tests/test_a.py", ONE_FAILS)]);
    let (first, _) = run(&root, None);
    assert!(matches!(first, Ok(1)), "the first run fails: {first:?}");
    let (result, stdout) = run(&root.join("tests"), Some("@.purba/failed.q"));
    assert!(matches!(result, Ok(1)), "the rerun fails again: {result:?}");
    assert_eq!(
        subjects(&stdout),
        ["tests/test_a.py::test_sub failed"],
        "the path of @ starts at the root, so the rerun from tests/ runs only test_sub"
    );
}

#[test]
fn a_rerun_of_an_id_that_names_nothing_now_is_an_invocation_error() {
    let root = project(
        "renamed",
        &[
            ("tests/test_a.py", PASSES),
            (".purba/failed.q", "tests/test_a.py::test_gone\n"),
        ],
    );
    let (result, stdout) = run(&root, Some("@.purba/failed.q"));
    let gone = "tests/test_a.py::test_gone";
    assert!(
        matches!(&result, Err(Error::Unnamed(Unnamed::Nothing { term, .. })) if term == gone),
        "an id of the file names nothing, as a typed id would: {result:?}"
    );
    assert_eq!(stdout, "", "no line and no count print");
}

#[test]
fn the_path_of_an_at_term_may_leave_the_root() {
    let root = project("beside", &[("tests/test_a.py", ONE_FAILS)]);
    let beside = root
        .parent()
        .expect("the project has a folder")
        .join("beside.q");
    fs::write(&beside, "tests/test_a.py::test_sub\n").expect("the test writes beside the root");
    let (result, stdout) = run(&root, Some("@../beside.q"));
    assert!(
        matches!(result, Ok(1)),
        "the file beside the root names test_sub: {result:?}"
    );
    assert_eq!(
        subjects(&stdout),
        ["tests/test_a.py::test_sub failed"],
        "the query of the file outside the root picks the test"
    );
}

#[test]
fn a_run_with_no_failure_removes_the_file_and_its_rerun_cannot_read_it() {
    let root = project(
        "removed",
        &[
            ("tests/test_a.py", PASSES),
            (".purba/failed.q", "tests/test_a.py::test_gone\n"),
        ],
    );
    let (result, stdout) = run(&root, None);
    assert!(matches!(result, Ok(0)), "the run passes: {result:?}");
    assert!(
        !stdout.contains(".purba/failed.q"),
        "no line names the file: {stdout}"
    );
    assert!(
        !root.join(".purba/failed.q").exists(),
        "a run with no failure removes the file"
    );
    let (rerun, stdout) = run(&root, Some("@.purba/failed.q"));
    let words = rerun
        .expect_err("a file that is not there is an error")
        .to_string();
    assert!(
        words.starts_with("cannot read .purba/failed.q: "),
        "the error names the file: {words}"
    );
    assert_eq!(stdout, "", "no line and no count print");
}

#[test]
fn a_run_with_a_failure_that_cannot_write_the_file_is_an_error_and_prints_no_count() {
    let root = project(
        "unwritable",
        &[("tests/test_a.py", ONE_FAILS), (".purba", "a file")],
    );
    let (result, stdout) = run(&root, None);
    let error = result.expect_err("a file in place of .purba/ is an error");
    assert!(
        matches!(error, Error::Unwritten { code: 3, .. }),
        "with no internal error, the run exits 3: {error:?}"
    );
    let words = error.to_string();
    assert!(
        words.starts_with("cannot write .purba/failed.q: "),
        "the error names the file: {words}"
    );
    let last = stdout.lines().rfind(|line| !line.starts_with(' '));
    assert!(
        last.is_some_and(|line| line.starts_with("tests/test_a.py::test_sub ")),
        "the line of the last test ends stdout, and the error takes the place of the count: \
         {stdout}"
    );
}

#[test]
fn an_internal_error_keeps_its_exit_code_when_the_file_cannot_be_written() {
    let root = project(
        "unwritable_internal",
        &[("tests/test_a.py", ONE_FAILS), (".purba", "a file")],
    );
    let argv = ["purba".to_owned()];
    let mut out = Vec::new();
    let result = purba_command::run_with(&argv, &root, &[], Ok(&mut out), |facts, tests| {
        assert!(
            !tests.contains(&"test_sub"),
            "the rewrite of tests/test_a.py panics"
        );
        purba_assertion::rewrite(facts, tests)
    });
    assert!(
        matches!(result, Err(Error::Unwritten { code: 125, .. })),
        "the internal error of the rewrite blocks both tests, and outweighs the invocation \
         error of the write: {result:?}"
    );
    let Err(error) = result else {
        unreachable!("the assert above holds an error");
    };
    assert_eq!(error.code(), 125, "the stop exits 125");
    let lines = error.lines();
    assert!(
        matches!(lines.as_slice(), [line] if line.starts_with("purba: invocation error: ")),
        "the stop writes one invocation error to stderr: {lines:?}"
    );
}

#[test]
fn a_run_with_no_failure_that_cannot_remove_the_file_is_an_error() {
    let root = project(
        "unremovable",
        &[
            ("tests/test_a.py", PASSES),
            (".purba/failed.q/inside", "a folder in place of the file"),
        ],
    );
    let (result, _) = run(&root, None);
    let words = result
        .expect_err("a folder in place of the file is an error")
        .to_string();
    assert!(
        words.starts_with("cannot remove .purba/failed.q: "),
        "the error names the file: {words}"
    );
}

#[test]
fn a_run_that_stops_before_the_tests_leaves_the_file_as_it_was() {
    for (name, file) in [
        ("stopped_dial", "[tool.purba]\nnope = 1\n"),
        ("stopped_toml", "[tool.purba\n"),
    ] {
        let root = project(
            name,
            &[
                ("tests/test_a.py", ONE_FAILS),
                (".purba/failed.q", "tests/test_a.py::test_old\n"),
                ("pyproject.toml", file),
            ],
        );
        let (result, stdout) = run(&root, None);
        assert!(
            matches!(result, Ok(4)),
            "{name}: the project's file gives a project error: {result:?}"
        );
        assert!(
            !stdout.contains(".purba/failed.q"),
            "{name}: no line names the file: {stdout}"
        );
        assert_eq!(
            read(&root.join(".purba/failed.q")),
            "tests/test_a.py::test_old\n",
            "{name}: the file of the earlier run stays"
        );
    }
}

#[test]
fn a_run_with_an_implicit_root_writes_the_file_in_that_root() {
    let root = folder("implicit");
    write(&root, &[("tests/test_a.py", ONE_FAILS)]);
    fs::create_dir_all(root.join(".git")).expect("the test makes .git");
    let variables = [(OsString::from("PURBA_IMPLICIT_ROOT"), OsString::from("1"))];
    let (result, _) = run_set(&root.join("tests"), None, &variables);
    assert!(matches!(result, Ok(1)), "a failed case exits 1: {result:?}");
    assert_eq!(
        read(&root.join(".purba/failed.q")),
        line_of(&["tests/test_a.py::test_sub"]),
        "the folder that holds .git is the root, and holds .purba/"
    );
}

#[test]
fn a_test_that_selection_refuses_goes_in_the_file_and_its_rerun_refuses_it_again() {
    let class = "class TestGroup:\n    def test_in_class(self):\n        assert 1 == 1\n";
    let root = project("refused", &[("tests/test_r.py", class)]);
    let (result, _) = run(&root, None);
    assert!(
        matches!(result, Ok(4)),
        "a refused test is a project error: {result:?}"
    );
    assert_eq!(
        read(&root.join(".purba/failed.q")),
        line_of(&["tests/test_r.py::TestGroup::test_in_class"]),
        "the count counts a refused test as blocked, so the file holds it"
    );
    let (rerun, stdout) = run(&root, Some("@.purba/failed.q"));
    assert!(
        matches!(rerun, Ok(4)),
        "the id names the refused test, so the rerun refuses it again: {rerun:?}"
    );
    assert!(
        stdout
            .lines()
            .any(|line| line.starts_with("tests/test_r.py::TestGroup::test_in_class ")),
        "the rerun prints the line of the refused test: {stdout}"
    );
    assert!(
        names_the_file(&stdout),
        "the refused test is blocked again, so the last line names the file: {stdout}"
    );
}
