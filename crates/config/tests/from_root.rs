use std::path::Path;

use purba_config::FromRoot;

#[test]
fn a_path_under_the_root_starts_at_the_root_and_joins_back() {
    let root = Path::new("/project");
    let path = FromRoot::under(root, Path::new("/project/tests/test_a.py"))
        .expect("the path lies under the root");
    assert_eq!(
        path.as_path(),
        Path::new("tests/test_a.py"),
        "the path starts at the root"
    );
    assert_eq!(
        path.at(root),
        Path::new("/project/tests/test_a.py"),
        "the root joins the path back to the path it came from"
    );
}

#[test]
fn a_path_outside_the_root_makes_no_path_from_the_root() {
    assert_eq!(
        FromRoot::under(Path::new("/project"), Path::new("/other/test_a.py")),
        None,
        "a path outside the root has no path from the root"
    );
}
