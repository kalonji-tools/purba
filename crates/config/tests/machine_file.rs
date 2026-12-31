use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use purba_config::{Dial, Level, MachineFile, machine_files};

/// A dial for the test that changes no outcome: a whole number under `width`, 80 by default.
static WIDTH: Dial<i64> = Dial::new(
    "width",
    |value| {
        value
            .as_integer()
            .ok_or_else(|| vec!["width is not a number".to_owned()])
    },
    || 80,
);

/// The path of the file `name`, which holds `text`.
fn written(name: &str, text: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).expect("the test writes the file");
    path
}

/// The file `name` of the user, which holds `text`.
fn users(name: &str, text: &str) -> MachineFile {
    MachineFile::read(&written(name, text), Level::User)
        .expect("the test writes TOML")
        .expect("the test wrote the file")
}

/// The path and the level of each file, where the environment holds `variables`.
fn files(variables: &[(&str, &str)]) -> Vec<(PathBuf, Level)> {
    let variables: Vec<_> = variables
        .iter()
        .map(|&(name, value)| (OsString::from(name), OsString::from(value)))
        .collect();
    machine_files(&variables)
}

#[test]
fn a_dial_takes_its_value_from_the_file_with_the_level_of_the_file() {
    for level in [Level::User, Level::System] {
        let file = MachineFile::read(&written("width.toml", "width = 100"), level)
            .expect("the test writes TOML")
            .expect("the test wrote the file");

        let set = file.resolve(&WIDTH).expect("a number is no error");

        assert_eq!(
            set.map(|set| (set.value, set.level)),
            Some((100, level)),
            "the value of the file, and its level"
        );
    }
}

#[test]
fn a_file_with_no_key_sets_nothing_so_that_a_lower_level_counts() {
    let set = users("empty.toml", "")
        .resolve(&WIDTH)
        .expect("no key is no error");

    assert!(set.is_none(), "the default is not a value of the file");
}

#[test]
fn a_value_that_the_dial_refuses_gives_the_words_of_the_dial() {
    let set = users("wrong.toml", "width = \"wide\"").resolve(&WIDTH);

    assert_eq!(
        set.map(|_| ()),
        Err(vec!["width is not a number".to_owned()]),
        "the words of the dial's part"
    );
}

#[test]
fn a_file_that_is_not_there_is_no_error_and_one_that_purba_cannot_read_is() {
    let missing = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no folder/purba.toml");

    assert!(
        matches!(MachineFile::read(&missing, Level::User), Ok(None)),
        "no file"
    );
    let error = MachineFile::read(&written("broken.toml", "width = "), Level::User)
        .expect_err("the file is no TOML");
    assert!(
        error.starts_with("TOML parse error at line 1, column 9: "),
        "{error}"
    );
    let error = MachineFile::read(Path::new(env!("CARGO_TARGET_TMPDIR")), Level::User)
        .expect_err("a folder holds no text");
    assert!(error.starts_with("Is a directory"), "{error}");
}

#[test]
fn each_key_that_the_file_may_not_set_gives_its_advice_or_the_nearest_dial() {
    let file = users(
        "refused.toml",
        "width = 1\nwidths = 1\ntest-files = []\nrandom-seed = 4\nsomething = 1",
    );

    assert_eq!(
        file.refused(
            &["width"],
            &[("test-files", "move it"), ("random-seed", "remove it"),]
        ),
        [
            "random-seed can change an outcome, so this file may not set it: remove it",
            "something is no setting of purba",
            "test-files can change an outcome, so this file may not set it: move it",
            "widths is no setting of purba; the nearest is width",
        ],
        "one line for each key, in the order of the keys"
    );
}

#[test]
fn the_users_file_comes_first_from_the_folder_that_xdg_names_or_from_the_home_folder() {
    let home = ("HOME", "/home/ann");
    let systems = (PathBuf::from("/etc/purba/purba.toml"), Level::System);
    let both = |users: &str| vec![(PathBuf::from(users), Level::User), systems.clone()];

    assert_eq!(
        files(&[home, ("XDG_CONFIG_HOME", "/xdg")]),
        both("/xdg/purba/purba.toml"),
        "XDG_CONFIG_HOME comes first"
    );
    // https://specifications.freedesktop.org/basedir/0.8/#variables
    for ignored in ["", "xdg"] {
        assert_eq!(
            files(&[home, ("XDG_CONFIG_HOME", ignored)]),
            both("/home/ann/.config/purba/purba.toml"),
            "an empty value and a relative path count as unset"
        );
    }
    for unknown in [&[][..], &[("HOME", "")]] {
        assert_eq!(
            files(unknown),
            std::slice::from_ref(&systems),
            "no folder is known, and purba reads none of the working folder"
        );
    }
}
