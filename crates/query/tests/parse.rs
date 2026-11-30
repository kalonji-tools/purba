use std::panic::resume_unwind;
use std::thread;

use purba_query::{Query, any_of, is_word, parse};

fn id(text: &str) -> Query {
    Query::Id(text.to_owned())
}

/// The stack of the thread that parses 255 levels, in bytes. A test thread
/// holds 2 MiB, and the parse of 255 groups needs most of it in a debug build
/// on macOS.
/// <https://doc.rust-lang.org/1.99.1/std/thread/index.html#stack-size>
const STACK: usize = 8 * 1024 * 1024;

/// What `deep` gives on a thread of [`STACK`], which takes the name of the
/// test's thread, so that an overflow names the test.
fn on_a_named_stack<T: Send + 'static>(deep: impl FnOnce() -> T + Send + 'static) -> T {
    thread::Builder::new()
        .name(thread::current().name().unwrap_or("deep").to_owned())
        .stack_size(STACK)
        .spawn(deep)
        .expect("the thread starts")
        .join()
        .unwrap_or_else(|panic| resume_unwind(panic))
}

/// The words of the refusal of `text`.
fn refused(text: &str) -> String {
    match parse(text) {
        Ok(tree) => panic!("the query {text:?} parses, to {tree:?}"),
        Err(refusal) => refusal.to_string(),
    }
}

#[test]
fn an_id_of_a_test_is_one_term() {
    assert_eq!(
        parse("tests/test_a.py::test_add"),
        Ok(id("tests/test_a.py::test_add")),
        "the id of a test is one term, with its path and its name"
    );
    assert_eq!(parse("tests"), Ok(id("tests")), "a bare word is an id");
}

#[test]
fn name_and_path_hold_their_literal() {
    assert_eq!(
        parse("name(add)"),
        Ok(Query::Name("add".to_owned())),
        "name() holds the part of a name"
    );
    assert_eq!(
        parse("path(tests/**/db_*.py)"),
        Ok(Query::Path("tests/**/db_*.py".to_owned())),
        "path() holds a glob"
    );
}

#[test]
fn not_binds_tightest_then_and_then_or() {
    assert_eq!(
        parse("a | b & !c"),
        Ok(Query::Or(vec![
            id("a"),
            Query::And(vec![id("b"), Query::Not(Box::new(id("c")))]),
        ])),
        "& binds tighter than |, and ! tighter than &"
    );
}

#[test]
fn not_binds_tighter_than_and() {
    assert_eq!(
        parse("!a & b"),
        Ok(Query::And(vec![Query::Not(Box::new(id("a"))), id("b")])),
        "! takes only the term after it"
    );
}

#[test]
fn a_chain_of_and_is_one_node() {
    assert_eq!(
        parse("a & b & c"),
        Ok(Query::And(vec![id("a"), id("b"), id("c")])),
        "three terms of & are one node"
    );
}

#[test]
fn parentheses_group_terms() {
    assert_eq!(
        parse("(a | b) & c"),
        Ok(Query::And(vec![Query::Or(vec![id("a"), id("b")]), id("c")])),
        "the group holds the |"
    );
}

#[test]
fn a_chain_of_one_operator_is_one_node() {
    assert_eq!(
        parse("a | b | c"),
        Ok(Query::Or(vec![id("a"), id("b"), id("c")])),
        "three terms of | are one node, so a long list is width and not depth"
    );
}

#[test]
fn spaces_may_stand_around_an_operator() {
    assert_eq!(
        parse("  a  &  ! b  "),
        Ok(Query::And(vec![id("a"), Query::Not(Box::new(id("b")))])),
        "spaces around a term and an operator change nothing"
    );
}

#[test]
fn a_query_nests_at_most_255_levels() {
    let deep = |levels: usize| format!("{}name(add){}", "(".repeat(levels), ")".repeat(levels));
    assert_eq!(
        on_a_named_stack(move || parse(&deep(255))),
        Ok(Query::Name("add".to_owned())),
        "255 levels of ( parse"
    );
    let words = "the query nests deeper than 255 levels at column 256";
    assert_eq!(refused(&deep(256)), words, "256 levels of ( are refused");
    assert_eq!(
        refused(&deep(10_000)),
        words,
        "10000 levels of ( are refused at the same column, before the parser reads them"
    );
    assert_eq!(
        refused(&format!("{}name(add)", "!".repeat(256))),
        words,
        "each ! opens a level too"
    );
    assert!(
        on_a_named_stack(|| parse(&format!("{}name(add)", "!".repeat(255))).is_ok()),
        "255 ! parse"
    );
}

#[test]
fn the_depth_error_names_the_column_of_the_opener_that_goes_too_deep() {
    assert_eq!(
        refused(&format!("name(a) & {}", "(".repeat(256))),
        "the query nests deeper than 255 levels at column 266",
        "ten characters stand before the 256th (, at column 266"
    );
}

#[test]
fn the_scan_of_depth_comes_before_the_parser() {
    assert_eq!(
        refused(&format!("name() {}", "(".repeat(256))),
        "the query nests deeper than 255 levels at column 263",
        "name() is a parse error, but the scan refuses the depth first"
    );
}

#[test]
fn a_level_closes_at_its_parenthesis_and_at_the_end_of_the_term_of_a_not() {
    let groups = vec!["(name(a))"; 256].join(" | ");
    assert!(
        parse(&groups).is_ok(),
        "256 groups side by side nest one level"
    );
    let nots = vec!["!name(a)"; 256].join(" | ");
    assert!(
        parse(&nots).is_ok(),
        "256 terms under ! side by side nest one level"
    );
}

#[test]
fn an_at_term_holds_the_path_of_its_file() {
    assert_eq!(
        parse("@.purba/failed.q"),
        Ok(Query::At(".purba/failed.q".to_owned())),
        "@ and a path name the query that the file at that path holds"
    );
    assert_eq!(
        parse("@.purba/failed.q & path(tests/fast/**)"),
        Ok(Query::And(vec![
            Query::At(".purba/failed.q".to_owned()),
            Query::Path("tests/fast/**".to_owned()),
        ])),
        "@ is one term among the others"
    );
    assert_eq!(
        parse("@../other.q"),
        Ok(Query::At("../other.q".to_owned())),
        "the path of @ may leave the root"
    );
}

#[test]
fn an_at_term_needs_a_path_right_after_it() {
    assert_eq!(
        refused("@"),
        "column 2: expected a path",
        "@ alone names no file"
    );
    assert_eq!(
        refused("@ .purba/failed.q"),
        "column 2: expected a path",
        "the path follows @ with no space"
    );
}

#[test]
fn an_empty_term_and_a_letter_outside_the_set_are_parse_errors() {
    assert_eq!(
        refused("name()"),
        "column 6: expected a name",
        "name() holds a part of a name"
    );
    assert_eq!(
        refused("tests/*"),
        "column 7: expected &, | or the end of the query",
        "* stands only in path()"
    );
}

#[test]
fn a_tag_is_a_term() {
    assert_eq!(
        parse("tag(slow)"),
        Ok(Query::Tag("slow".to_owned())),
        "tag( takes the word of a tag"
    );
    assert_eq!(
        parse("name(add) | !tag(slow-io_2)"),
        Ok(Query::Or(vec![
            Query::Name("add".to_owned()),
            Query::Not(Box::new(Query::Tag("slow-io_2".to_owned()))),
        ])),
        "a tag holds letters, digits, _ and -, and stands among the other terms"
    );
}

#[test]
fn a_tag_holds_only_letters_digits_underscores_and_hyphens() {
    assert_eq!(
        refused("tag()"),
        "column 5: expected a tag",
        "tag() holds no word"
    );
    assert_eq!(
        refused("tag(a.b)"),
        "column 6: expected )",
        "a dot ends the word of a tag, though an id takes it"
    );
}

#[test]
fn a_missing_term_names_what_may_stand_there() {
    let expected = "expected an id, name(, path(, tag(, @, ! or (";
    assert_eq!(
        refused("name(add) &"),
        format!("column 12: {expected}"),
        "a term must follow &"
    );
    assert_eq!(
        refused(""),
        format!("column 1: {expected}"),
        "an empty query"
    );
    assert_eq!(
        refused("(name(add)"),
        "column 11: expected &, | or )",
        "an unclosed ( names what may close it"
    );
    assert_eq!(
        refused("name(add) name(sub)"),
        "column 11: expected &, | or the end of the query",
        "two terms need an operator between them"
    );
}

#[test]
fn the_text_of_three_ids_parses_back_to_the_three_ids_in_their_order() {
    let ids = [
        "tests/test_b.py::TestGroup::test_in_class",
        "tests/test_b.py::test_one",
        "tests/test_b.py::test_two",
    ]
    .map(str::to_owned);
    let text = any_of(&ids);
    assert_eq!(
        text,
        "tests/test_b.py::TestGroup::test_in_class | tests/test_b.py::test_one \
         | tests/test_b.py::test_two",
        "the ids in their order, joined by | with a space on each side"
    );
    assert_eq!(
        parse(&text),
        Ok(Query::Or(ids.iter().map(|each| id(each)).collect())),
        "the text parses back to the three ids, in their order"
    );
}

#[test]
fn the_text_of_one_id_is_the_id() {
    let ids = ["tests/test_a.py::test_sub".to_owned()];
    let text = any_of(&ids);
    assert_eq!(text, "tests/test_a.py::test_sub", "one id is its own text");
    assert_eq!(
        parse(&text),
        Ok(id("tests/test_a.py::test_sub")),
        "the text parses back to the id"
    );
}

#[test]
fn the_text_keeps_the_order_of_the_ids() {
    let ids = ["tests/test_b.py::test_two", "tests/test_b.py::test_one"].map(str::to_owned);
    assert_eq!(
        any_of(&ids),
        "tests/test_b.py::test_two | tests/test_b.py::test_one",
        "the ids keep their order, and are not sorted"
    );
}

#[test]
fn no_id_gives_an_empty_text() {
    assert_eq!(any_of(&[]), "", "no id gives an empty text");
}

#[test]
fn an_id_holds_each_character_that_python_takes_in_a_name() {
    let ids = [
        "tests/test_dot.py::test_a·b",
        "tests/test_hi.py::test_नमस्ते",
        "tests/test_cls.py::TestA·B::test_x",
    ]
    .map(str::to_owned);
    assert_eq!(
        parse(&any_of(&ids)),
        Ok(Query::Or(ids.iter().map(|each| id(each)).collect())),
        "the text of the three ids parses back to the three ids"
    );
    assert_eq!(
        parse("name(a·b)"),
        Ok(Query::Name("a·b".to_owned())),
        "name() holds such a character too"
    );
}

#[test]
fn path_at_and_a_call_take_each_character_that_python_takes_in_a_name() {
    assert_eq!(
        parse("path(tests/a·b/*.py)"),
        Ok(Query::Path("tests/a·b/*.py".to_owned())),
        "path() holds such a character in its glob"
    );
    assert_eq!(
        parse("@a·b.q"),
        Ok(Query::At("a·b.q".to_owned())),
        "@ holds such a character in its path"
    );
    assert!(
        matches!(parse("a·b(tests)"), Ok(Query::Call { name, .. }) if name == "a·b"),
        "the word of a call holds such a character"
    );
}

#[test]
fn no_operator_of_a_query_and_no_white_space_stands_in_a_word() {
    for c in [
        '!', '&', '|', '(', ')', '@', '*', '?', ' ', '\t', '\r', '\n',
    ] {
        assert!(!is_word(c), "{c:?} ends a word");
    }
}
