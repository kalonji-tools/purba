use purba_errors::{edits, either, near, nearest};

#[test]
fn an_edit_changes_adds_or_drops_one_letter_or_swaps_two_neighbours() {
    for (one, other, count) in [
        ("test", "test", 0),
        ("test", "best", 1),
        ("test", "tests", 1),
        ("test", "tst", 1),
        ("tset", "test", 1),
        ("toast", "test", 2),
        ("latest", "test", 2),
        ("abc", "", 3),
        ("", "abc", 3),
        ("ca", "abc", 3),
        ("Test", "test", 1),
        ("aé", "aè", 1),
        ("é", "e", 1),
    ] {
        assert_eq!(edits(one, other), count, "{one} to {other}");
    }
}

#[test]
fn a_name_is_near_within_a_third_of_the_letters_of_the_word() {
    for (word, names, found) in [
        ("tset", &["test"][..], &["test"][..]),
        ("tst", &["test"], &["test"]),
        ("best", &["test"], &["test"]),
        ("latest", &["test"], &["test"]),
        ("toast", &["test"], &[]),
        ("porbo:", &["purba:"], &["purba:"]),
        ("slwo", &["network", "slow"], &["slow"]),
        ("a.b", &["slow"], &[]),
        ("m", &["n"], &["n"]),
        ("autx", &["title", "author"], &[]),
        ("PURBA_WORK", &["PURBA_WORKERS"], &["PURBA_WORKERS"]),
        ("plates", &["platform"], &[]),
        ("aé", &["aè"], &["aè"]),
        ("ééé", &["ééééé"], &[]),
        ("x", &[], &[]),
    ] {
        assert_eq!(near(word, names), found, "{word} among {names:?}");
    }
}

#[test]
fn a_tie_gives_each_tied_name_in_the_order_given() {
    assert_eq!(
        near("user4", &["user2", "user3", "user1"]),
        ["user2", "user3", "user1"],
        "three names one edit away"
    );
    assert_eq!(
        near("user4", &["user2", "connection_timeout", "user1"]),
        ["user2", "user1"],
        "a farther name stays out"
    );
    assert_eq!(
        nearest(
            "few",
            &["test_lend", "test_lend", "test_member", "test_lend"]
        ),
        ["test_lend"],
        "a name given twice is one name, as when each case gives the name of its test"
    );
    assert_eq!(
        nearest("x", &["cd", "ab"]),
        ["cd", "ab"],
        "a tie at any distance"
    );
}

#[test]
fn the_nearest_names_are_the_fewest_edits_at_any_distance() {
    assert_eq!(
        nearest("fast", &["tests"]),
        ["tests"],
        "a far name is still the nearest"
    );
    assert_eq!(
        nearest("tset-files", &["workers", "test-files"]),
        ["test-files"],
        "the fewest edits"
    );
    assert_eq!(nearest("x", &[]), [""; 0], "no name, no nearest");
}

#[test]
fn either_joins_the_names_with_or() {
    assert_eq!(either(&[""; 0]), None, "no name");
    assert_eq!(either(&["a"]), Some("a".to_owned()), "one name");
    assert_eq!(either(&["a", "b"]), Some("a or b".to_owned()), "two names");
    assert_eq!(
        either(&["a", "b", "c"]),
        Some("a, b or c".to_owned()),
        "a comma before each name but the last two"
    );
    assert_eq!(
        either(&[1, 2]),
        Some("1 or 2".to_owned()),
        "each name as it displays"
    );
}
