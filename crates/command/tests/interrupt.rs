use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use purba_command::Error;
use pyo3::Python;

const PASSING: &str = "def test_one():\n    assert 1 == 1\n";

/// Runs purba in a project of its own named `name`, which holds each of
/// `files` and no file of an earlier run, and gives what `run_with` returned
/// and stdout. With no `pyproject`, the project holds `.git` and no
/// `pyproject.toml`, and `PURBA_IMPLICIT_ROOT` is `1`.
fn run_project(
    name: &str,
    pyproject: Option<&str>,
    files: &[(&str, &str)],
) -> (Result<u8, Error>, String) {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("interrupt")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("the test removes its earlier project");
    }
    fs::create_dir_all(&root).expect("the test makes its project");
    let variables = pyproject.map_or_else(
        || {
            fs::create_dir_all(root.join(".git")).expect("the test makes .git");
            vec![(OsString::from("PURBA_IMPLICIT_ROOT"), OsString::from("1"))]
        },
        |text| {
            fs::write(root.join("pyproject.toml"), text)
                .expect("the test writes the project's file");
            Vec::new()
        },
    );
    for (path, text) in files {
        fs::write(root.join(path), text).expect("the test writes its module");
    }
    let argv = ["purba".to_owned()];
    let mut out = Vec::new();
    let result = purba_command::run_with(
        &argv,
        &root,
        &variables,
        Some(81),
        Ok(&mut out),
        purba_assertion::rewrite,
    );
    (
        result,
        String::from_utf8(out).expect("reporting writes UTF-8"),
    )
}

// purba's signal handler keeps the first signal for the life of the process.
// So the signal of this binary lives in this one test.
#[test]
fn an_interrupt_before_selection_ends_gives_no_count_at_each_stop_before_the_tests() {
    purba_execution::set_hooks().expect("purba's signal handler takes SIGINT");
    Python::attach(|py| {
        py.run(
            c"import signal\nsignal.raise_signal(signal.SIGINT)",
            None,
            None,
        )
    })
    .expect("purba's signal handler raises nothing outside a call");
    let platform = format!(
        "[tool.purba.platform]\n{} = \"tests/absent.py\"\n",
        std::env::consts::OS
    );
    for (name, pyproject, files) in [
        (
            "a_module",
            Some("[tool.purba]\n"),
            &[("test_a.py", PASSING)][..],
        ),
        (
            "a_module_that_does_not_parse",
            Some("[tool.purba]\n"),
            &[("test_a.py", "def test_one(:\n")][..],
        ),
        ("an_implicit_root", None, &[("test_a.py", PASSING)][..]),
        ("no_test_file", Some("[tool.purba]\n"), &[][..]),
        (
            "a_project_file_that_is_not_toml",
            Some("[tool.purba\n"),
            &[("test_a.py", PASSING)][..],
        ),
        (
            "a_refused_dial",
            Some("[tool.purba]\ntest-files = []\n"),
            &[("test_a.py", PASSING)][..],
        ),
        (
            "a_refused_platform",
            Some(platform.as_str()),
            &[("test_a.py", PASSING)][..],
        ),
    ] {
        let (result, stdout) = run_project(name, pyproject, files);
        let Err(error) = result else {
            panic!("{name}: the run ends as interrupted: {result:?}");
        };
        assert!(
            matches!(error, Error::Interrupted),
            "{name}: the run ends as interrupted: {error:?}"
        );
        assert_eq!(
            (error.code(), error.lines()),
            (130, Vec::<String>::new()),
            "{name}: the stop gives 130 and no line on stderr"
        );
        assert_eq!(
            stdout, "",
            "{name}: no line and no count print, not even the notice of an implicit root"
        );
    }
}
