use std::ffi::{OsStr, OsString};

use purba_config::{CommandLine, Environment, Flag, Level, Variable};

/// A dial for the test: `--workers`, or `PURBA_WORKERS`, a whole number, 1 by
/// default.
static WORKERS: Flag<i64> = Flag::new(
    "--workers",
    |value| number("--workers", value),
    Variable::new(
        "PURBA_WORKERS",
        |value: &OsStr| number("PURBA_WORKERS", value.to_str()),
        || 1,
    ),
);

fn number(name: &str, value: Option<&str>) -> Result<i64, Vec<String>> {
    value
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| vec![format!("{name} is {value:?}")])
}

fn typed(arguments: &[&str]) -> (CommandLine, Vec<String>) {
    let arguments: Vec<String> = arguments.iter().map(|&word| word.to_owned()).collect();
    CommandLine::new(&arguments, &[WORKERS.name()], &[])
}

/// The value of the dial and its level, where the tester types `arguments` and
/// sets `PURBA_WORKERS` to `variable`, if any.
fn workers(arguments: &[&str], variable: Option<&str>) -> Result<(i64, Level), Vec<String>> {
    let environment = Environment::new(
        variable.map(|value| (OsString::from("PURBA_WORKERS"), OsString::from(value))),
    );
    typed(arguments)
        .0
        .resolve(&WORKERS, &environment)
        .map(|resolved| (resolved.value, resolved.level))
}

#[test]
fn a_flag_takes_its_value_from_the_next_argument_or_from_after_the_equals_sign() {
    for arguments in [
        ["--workers", "4", "a.py"].as_slice(),
        &["a.py", "--workers", "4"],
        &["--workers=4", "a.py"],
    ] {
        assert_eq!(
            workers(arguments, None),
            Ok((4, Level::CommandLine)),
            "{arguments:?}: the value of the flag"
        );
        assert_eq!(
            typed(arguments).1,
            ["a.py"],
            "{arguments:?}: the arguments that are no flag"
        );
    }
}

#[test]
fn the_command_line_beats_the_environment_which_beats_the_default() {
    assert_eq!(
        workers(&["--workers", "4"], Some("2")),
        Ok((4, Level::CommandLine)),
        "the flag beats the variable"
    );
    assert_eq!(
        workers(&[], Some("2")),
        Ok((2, Level::Environment)),
        "the variable beats the default"
    );
    assert_eq!(
        workers(&[], None),
        Ok((1, Level::Default)),
        "no level sets the dial"
    );
}

#[test]
fn a_wrong_value_of_each_level_gives_its_words() {
    let flag = "--workers is Some(\"four\")".to_owned();
    let variable = "PURBA_WORKERS is Some(\"two\")".to_owned();
    assert_eq!(
        workers(&["--workers", "four"], Some("two")),
        Err(vec![flag, variable.clone()]),
        "the words of both levels, the flag first"
    );
    assert_eq!(
        workers(&["--workers", "4"], Some("two")),
        Err(vec![variable]),
        "a right flag hides no wrong variable"
    );
    assert_eq!(
        workers(&["--workers"], None),
        Err(vec!["--workers is None".to_owned()]),
        "a flag with no value"
    );
}

#[test]
fn a_flag_typed_twice_repeats() {
    assert!(
        typed(&["--workers", "4", "--workers=4"]).0.repeats(),
        "the same flag in both forms"
    );
    assert!(!typed(&["--workers", "4"]).0.repeats(), "one flag");
}
