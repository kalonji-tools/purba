use std::fs;
use std::path::{Path, PathBuf};

use purba_config::{Met, Walk, walk};

/// A new, empty folder for the test `name`, with a folder `.git` in it, so
/// that the walk up stops there. Canonical, as the walk names a folder.
fn repository(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("walk")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("the test removes its old folder");
    }
    fs::create_dir_all(folder.join(".git")).expect("the test makes its folder");
    folder.canonicalize().expect("the test's folder exists")
}

/// Writes `text` at `path` under `folder`, and makes each folder on its way.
fn write(folder: &Path, path: &str, text: &str) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().expect("a file has a folder"))
        .expect("the test makes the folders");
    fs::write(path, text).expect("the test writes the file");
}

/// What the walk met at `path` from the working folder, in `folder`.
fn met(path: &str, folder: &Path) -> Met {
    Met {
        path: PathBuf::from(path),
        folder: folder.to_owned(),
    }
}

#[test]
fn with_no_tool_purba_the_walk_names_the_project_and_the_folder_that_holds_git() {
    let project = repository("project");
    write(&project, "pyproject.toml", "[project]\nname = \"p\"\n");
    let start = project.join("tests/sub");
    fs::create_dir_all(&start).expect("the test makes the working folder");
    assert_eq!(
        walk(&start),
        Walk::Missing {
            project: Some(met("../../pyproject.toml", &project)),
            git: Some(met("../..", &project)),
            start: start.clone(),
        },
        "the pyproject.toml of the project, and the folder that holds .git, from the working folder"
    );

    let bare = repository("bare");
    let start = bare.join("tests");
    fs::create_dir_all(&start).expect("the test makes the working folder");
    assert_eq!(
        walk(&start),
        Walk::Missing {
            project: None,
            git: Some(met("..", &bare)),
            start: start.clone(),
        },
        "no project, and the folder that holds .git, from the working folder"
    );
}

#[test]
fn the_walk_stops_at_a_git_file() {
    let above = repository("git_file");
    write(&above, "pyproject.toml", "[tool.purba]\n");
    write(&above, "worktree/.git", "gitdir: elsewhere\n");
    let start = above.join("worktree");
    assert_eq!(
        walk(&start),
        Walk::Missing {
            project: None,
            git: Some(met(".", &start)),
            start: start.clone(),
        },
        "the [tool.purba] above the .git file is not the root"
    );
}

#[test]
fn a_pyproject_toml_that_is_not_toml_gives_its_words() {
    let top = repository("not_toml");
    write(&top, "pyproject.toml", "[tool.purba\n");
    let start = top.join("tests");
    fs::create_dir_all(&start).expect("the test makes the working folder");
    assert_eq!(
        walk(&start),
        Walk::Unread {
            file: PathBuf::from("../pyproject.toml"),
            words: "TOML parse error at line 1, column 12: unclosed table, expected `]`".to_owned(),
        },
        "the file from the working folder, and the line and the column of its error"
    );
}

#[test]
fn a_tool_purba_that_is_not_a_table_stops_the_walk_with_its_words() {
    for (name, text, kind) in [
        ("not_a_table_number", "[tool]\npurba = 1\n", "a number"),
        ("not_a_table_list", "[[tool.purba]]\n", "a list"),
    ] {
        let outer = repository(name);
        write(&outer, "pyproject.toml", "[tool.purba]\n");
        write(&outer, "inner/pyproject.toml", text);
        let start = outer.join("inner/tests");
        fs::create_dir_all(&start).expect("the test makes the working folder");
        assert_eq!(
            walk(&start),
            Walk::Unread {
                file: PathBuf::from("../pyproject.toml"),
                words: format!("purba under [tool] is {kind}; write a table, such as [tool.purba]"),
            },
            "the walk stops at the inner file, not at the [tool.purba] above it: {text:?}"
        );
    }
}

#[test]
fn a_tool_that_is_not_a_table_holds_no_purba_so_the_walk_passes_it() {
    let outer = repository("tool_not_a_table");
    write(&outer, "pyproject.toml", "[tool.purba]\n");
    write(&outer, "inner/pyproject.toml", "tool = 1\n");
    assert_eq!(
        walk(&outer.join("inner")),
        Walk::Found {
            file: met("../pyproject.toml", &outer),
            settings: toml::Table::new(),
        },
        "the walk passes the inner file, and stops at the [tool.purba] above it"
    );
}
