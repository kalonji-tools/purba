//! A test whose function carries `__purba_skip__`, the attribute that
//! `purba.skip_if` sets when its condition holds. The extension module is not
//! built here, so each module sets the attribute itself. Each test checks the
//! test and the kind of each line, and the exit code.

use std::fs;
use std::path::PathBuf;

/// Runs purba on the module `source`, as `test_m.py` in the project `project`.
/// Gives the test and the kind of each line above the count, and the exit code.
fn run(project: &str, source: &str) -> (Vec<(String, String)>, u8) {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("skip")
        .join(project);
    fs::create_dir_all(&root).expect("the test makes its project");
    fs::write(root.join("pyproject.toml"), "[tool.purba]\n")
        .expect("the test writes the project's file");
    let module = root.join("test_m.py");
    fs::write(&module, source).expect("the test writes its module");
    let argv = [
        "purba".to_owned(),
        module.to_str().expect("the path is UTF-8").to_owned(),
    ];
    let mut out = Vec::new();
    let code = purba_command::run_with(
        &argv,
        &root,
        &[],
        Some(81),
        Ok(&mut out),
        purba_assertion::rewrite,
    )
    .expect("the run finishes");
    let stdout = String::from_utf8(out).expect("reporting writes UTF-8");
    let lines = stdout
        .lines()
        .take_while(|line| !line.contains(" case"))
        .map(|line| {
            let (test, rest) = line.split_once(' ').expect("a line names its test");
            let kind = rest.split(':').next().unwrap_or(rest);
            (test.to_owned(), kind.to_owned())
        })
        .collect();
    (lines, code)
}

/// `test` and `kind` as one line of [`run`].
fn line(test: &str, kind: &str) -> (String, String) {
    (format!("test_m.py::{test}"), kind.to_owned())
}

#[test]
fn a_skipped_case_beside_a_passed_one_exits_0() {
    let (lines, code) = run(
        "beside",
        r#"def test_pipe():
    assert 1 == 1


test_pipe.__purba_skip__ = "needs a POSIX pipe"


def test_add():
    assert 1 + 1 == 2
"#,
    );

    assert_eq!(
        lines,
        [line("test_pipe", "skipped"), line("test_add", "passed")],
        "the skipped case, then the passed one, in source order"
    );
    assert_eq!(code, 0, "a skip never fails a run");
}

#[test]
fn a_run_whose_every_case_was_skipped_exits_2() {
    let (lines, code) = run(
        "every",
        r#"def test_pipe():
    assert 1 == 1


test_pipe.__purba_skip__ = "needs a POSIX pipe"
"#,
    );

    assert_eq!(
        lines,
        [line("test_pipe", "skipped")],
        "the one case is skipped"
    );
    assert_eq!(code, 2, "no case ran, so the run exits 2");
}
