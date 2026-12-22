use std::fs;
use std::path::{Path, PathBuf};

use purba_config::FromRoot;

/// The tests that selection hands on, and each test it refuses beside its
/// reasons, for the module that `text` holds in the file `name`.
fn judged(name: &str, text: &str) -> (Vec<String>, Vec<String>) {
    let file = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&file, text).expect("the test writes its module");
    let module = purba_parsing::parse(&file).expect("the module parses");
    let path = FromRoot::under(Path::new(""), Path::new("test_m.py"))
        .expect("each path starts at the empty path");
    let selected = purba_selection::select(&path, &purba_parsing::Facts::of(&module));
    (
        selected.tests().iter().map(ToString::to_string).collect(),
        selected
            .refused()
            .iter()
            .map(|refused| format!("{} {refused}", refused.test()))
            .collect(),
    )
}

/// The refusal of the decorator `name`, which is not purba's.
fn foreign(test: &str, name: &str) -> String {
    format!(
        "test_m.py::{test} [foreign-decorator] the decorator {name} is not purba's, \
         and purba cannot see what it does"
    )
}

#[test]
fn skip_if_through_purba_or_through_its_own_name_is_purbas() {
    let (tests, refused) = judged(
        "test_skip_if_forms.py",
        r#"import sys

import purba
from purba import skip_if


@purba.skip_if(sys.platform == "linux", "needs a POSIX pipe")
def test_module():
    assert 1 == 1


@skip_if(sys.platform == "linux", "needs a POSIX pipe")
def test_name():
    assert 1 == 1
"#,
    );

    assert_eq!(
        tests,
        ["test_m.py::test_module", "test_m.py::test_name"],
        "@purba.skip_if and @skip_if, each through an import with no alias, are purba's"
    );
    assert_eq!(refused, Vec::<String>::new(), "no test is refused");
}

#[test]
fn skip_if_through_an_alias_or_from_elsewhere_is_a_foreign_decorator() {
    let (tests, refused) = judged(
        "test_skip_if_aliases.py",
        r#"import sys

import purba as p
from purba import skip_if as off


@p.skip_if(sys.platform == "linux", "r")
def test_module_alias():
    assert 1 == 1


@off(sys.platform == "linux", "r")
def test_name_alias():
    assert 1 == 1
"#,
    );
    let (_, elsewhere) = judged(
        "test_skip_if_elsewhere.py",
        r#"import sys

from helpers import skip_if


@skip_if(sys.platform == "linux", "r")
def test_helper():
    assert 1 == 1
"#,
    );
    let (_, unimported) = judged(
        "test_skip_if_unimported.py",
        r#"import sys


@purba.skip_if(sys.platform == "linux", "r")
def test_module():
    assert 1 == 1
"#,
    );

    assert_eq!(tests, Vec::<String>::new(), "no test is handed on");
    assert_eq!(
        refused,
        [
            foreign("test_module_alias", "p.skip_if"),
            foreign("test_name_alias", "off"),
        ],
        "an alias of purba, or of skip_if, does not say what purba does"
    );
    assert_eq!(
        elsewhere,
        [foreign("test_helper", "skip_if")],
        "a skip_if that the module imports from elsewhere is not purba's"
    );
    assert_eq!(
        unimported,
        [foreign("test_module", "purba.skip_if")],
        "a skip_if of a module that does not import purba is not purba's"
    );
}

#[test]
fn purba_under_the_name_of_skip_if_or_skip_if_under_the_name_of_purba_is_a_foreign_decorator() {
    let (tests, refused) = judged(
        "test_skip_if_swapped.py",
        r#"import sys

import purba as skip_if
from purba import skip_if as purba


@skip_if(sys.platform == "linux", "r")
def test_name():
    assert 1 == 1


@purba.skip_if(sys.platform == "linux", "r")
def test_module():
    assert 1 == 1
"#,
    );

    assert_eq!(tests, Vec::<String>::new(), "no test is handed on");
    assert_eq!(
        refused,
        [
            foreign("test_name", "skip_if"),
            foreign("test_module", "purba.skip_if"),
        ],
        "a name that holds the other of purba's names does not say what purba does"
    );
}

#[test]
fn skip_if_whose_name_the_module_binds_again_is_refused() {
    let holds = "and purba cannot see what the name then holds";
    let (tests, refused) = judged(
        "test_skip_if_bound_name.py",
        r#"import sys

import purba
from purba import skip_if

skip_if = purba.skip_if


@skip_if(sys.platform == "linux", "r")
def test_name():
    assert 1 == 1


@purba.skip_if(sys.platform == "linux", "r")
def test_module():
    assert 1 == 1
"#,
    );
    let (_, module) = judged(
        "test_skip_if_bound_module.py",
        r#"import sys

import purba

purba = None


@purba.skip_if(sys.platform == "linux", "r")
def test_module():
    assert 1 == 1
"#,
    );
    let (_, dotted) = judged(
        "test_skip_if_bound_dotted.py",
        r#"import sys

import purba.sub.deep

purba = None


@purba.skip_if(sys.platform == "linux", "r")
def test_module():
    assert 1 == 1
"#,
    );

    assert_eq!(
        tests,
        ["test_m.py::test_module"],
        "the test that uses purba, which no line binds again, is handed on"
    );
    assert_eq!(
        refused,
        [format!(
            "test_m.py::test_name [name-bound-again] line 6 binds skip_if again, {holds}"
        )],
        "a binding of skip_if after its import refuses the test that uses it"
    );
    assert_eq!(
        module,
        [format!(
            "test_m.py::test_module [name-bound-again] line 5 binds purba again, {holds}"
        )],
        "a binding of purba after its import refuses the test that uses it"
    );
    assert_eq!(
        dotted,
        [format!(
            "test_m.py::test_module [name-bound-again] line 5 binds purba again, {holds}"
        )],
        "`import purba.sub.deep` binds purba, its first name, so a binding of purba after it \
         refuses the test that uses it"
    );
}

#[test]
fn a_condition_that_is_a_literal_is_refused() {
    let (tests, refused) = judged(
        "test_skip_if_literal.py",
        r#"import sys

import purba
from purba import skip_if


@purba.skip_if(True, "off")
def test_true():
    assert 1 == 1


@purba.skip_if(1, "off")
def test_one():
    assert 1 == 1


@purba.skip_if(-1, "off")
def test_signed():
    assert 1 == 1


@purba.skip_if("x", "off")
def test_string():
    assert 1 == 1


@purba.skip_if(None, "off")
def test_none():
    assert 1 == 1


@purba.skip_if(+1, "off")
def test_plus():
    assert 1 == 1


@purba.skip_if(False, "off")
def test_false():
    assert 1 == 1


@purba.skip_if(1.5, "off")
def test_float():
    assert 1 == 1


@purba.skip_if(b"x", "off")
def test_bytes():
    assert 1 == 1


@skip_if(True, "off")
def test_name():
    assert 1 == 1


@purba.skip_if(sys.platform == "linux", "off")
def test_condition():
    assert 1 == 1
"#,
    );

    assert_eq!(
        tests,
        ["test_m.py::test_condition"],
        "a condition that is no literal is handed on"
    );
    assert_eq!(
        refused,
        [
            "test_true",
            "test_one",
            "test_signed",
            "test_string",
            "test_none",
            "test_plus",
            "test_false",
            "test_float",
            "test_bytes",
            "test_name",
        ]
        .map(|test| format!("test_m.py::{test} the condition of skip_if is a literal")),
        "a literal, with or without a sign, switches the test off everywhere"
    );
}

#[test]
fn a_reason_from_a_name_and_two_skips_fit() {
    let (tests, refused) = judged(
        "test_skip_if_fit.py",
        r#"import os
import sys

import purba

REASON = "needs a POSIX pipe"


@purba.skip_if(sys.platform == "linux", REASON)
def test_named_reason():
    assert 1 == 1


@purba.skip_if(sys.platform == "linux", "needs Linux")
@purba.skip_if(os.name == "posix", "needs POSIX")
def test_twice():
    assert 1 == 1


@purba.skip_if(sys.platform == "linux", reason="needs Linux")
def test_keyword():
    assert 1 == 1


@purba.skip_if
def test_no_call():
    assert 1 == 1
"#,
    );

    assert_eq!(
        tests,
        [
            "test_m.py::test_named_reason",
            "test_m.py::test_twice",
            "test_m.py::test_keyword",
            "test_m.py::test_no_call",
        ],
        "selection never reads the reason, two skips fit, and the load refuses the call's \
         arguments"
    );
    assert_eq!(refused, Vec::<String>::new(), "no test is refused");
}

#[test]
fn another_decorator_beside_skip_if_is_named_alone() {
    let (_, refused) = judged(
        "test_skip_if_beside.py",
        r#"import sys

import purba


@keep
@purba.skip_if(sys.platform == "linux", "r")
def test_beside():
    assert 1 == 1
"#,
    );

    assert_eq!(
        refused,
        [foreign("test_beside", "keep")],
        "the refusal names only the decorator that is not purba's"
    );
}
