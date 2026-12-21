mod common;

use std::sync::{Mutex, PoisonError};

use common::module;
use purba_errors::{Error, Kind, Quote, Shown, Suppressed};
use purba_execution::{Gave, Marks, Module, Purba, Started};
use pyo3::Python;
use pyo3::types::{PyAnyMethods, PyModule};

/// The turn of a test to run Python:
/// <https://doc.rust-lang.org/book/ch11-02-running-tests.html>
static TURN: Mutex<()> = Mutex::new(());

/// Gives `work` purba's process while no other test of this file runs Python.
/// Each test of this file calls it, never `purba_execution::attach`.
fn attach<R>(work: impl for<'py> FnOnce(&Purba<'py>) -> R) -> R {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    common::attach(work)
}

/// The quote of an expectation that did not hold, with what it shows.
fn shown(assert: &str, expected: &str, reading: &str) -> Quote {
    Quote {
        assert: assert.to_owned(),
        shown: Some(Shown::Values {
            expected: expected.to_owned(),
            reading: reading.to_owned(),
            why: None,
        }),
    }
}

/// The outcome or the error of one case that a zygote ran, and what its
/// suppressions gave.
type Ran = (Result<Kind, Error>, Suppressed);

/// The result of the load, then each of `functions`, run under `suppressions`
/// in a process that a zygote forks.
fn through(
    module: &Module,
    functions: &[&str],
    suppressions: &[(&str, &str)],
) -> (Result<(), String>, Vec<Ran>) {
    let marks = Marks {
        suppressions: suppressions.to_vec(),
        ..Marks::default()
    };
    under(module, functions, &marks)
}

/// The result of the load, then each of `functions`, run under `marks` in a
/// process that a zygote forks.
fn under(module: &Module, functions: &[&str], marks: &Marks<'_>) -> (Result<(), String>, Vec<Ran>) {
    attach(|purba: &Purba<'_>| {
        let mut zygote = match purba.zygote(module) {
            Started::Loaded(zygote, _) => zygote,
            Started::Stopped(stop) => return (Err(stop.error.line()), Vec::new()),
            Started::Unreached => panic!("no interrupt is kept"),
        };
        let out = functions
            .iter()
            .map(|function| match zygote.run(function, marks) {
                Gave::Ran(ran) => (
                    ran.result.map(|outcome| outcome.kind().clone()),
                    ran.suppressed,
                ),
                other => panic!("the test runs: {other:?}"),
            })
            .collect();
        (Ok(()), out)
    })
}

fn results(module: &Module, functions: &[&str]) -> Vec<Result<Kind, String>> {
    let (load, out) = through(module, functions, &[]);
    load.expect("the module loads");
    out.into_iter()
        .map(|(result, _)| result.map_err(|error| error.to_string()))
        .collect()
}

fn kinds(module: &Module, functions: &[&str]) -> Vec<Kind> {
    results(module, functions)
        .into_iter()
        .map(|result| result.expect("the test runs"))
        .collect()
}

#[test]
fn the_three_tests_of_test_a_pass_fail_and_state_no_expectation() {
    let test_a = module(
        "test_a.py",
        "def test_one():\n    assert 1 == 1\n\n\
         def test_two():\n    assert 1 == 2\n\n\
         def test_three():\n    pass\n",
    );
    assert_eq!(
        results(&test_a, &["test_one", "test_two", "test_three"]),
        [
            Ok(Kind::Passed),
            Ok(Kind::Failed {
                asserts: vec![shown("assert 1 == 2", "2", "1")]
            }),
            Err("[no-expectation] no expectation stated".to_owned()),
        ],
        "one outcome or error for each test, in order",
    );
}

#[test]
fn a_module_level_assert_is_no_expectation_of_a_test() {
    let test_level = module(
        "test_level.py",
        "assert True\n\ndef test_none():\n    pass\n",
    );
    assert_eq!(
        results(&test_level, &["test_none"]),
        [Err("[no-expectation] no expectation stated".to_owned())],
        "the module-level assert ran before the test's call",
    );
}

#[test]
fn a_worker_loads_each_module_once() {
    // Each process that runs the body writes a line to `loads`. If each test's
    // process loads the module, `loads` holds three lines.
    let loads = std::env::temp_dir().join(format!("purba-once-{}", std::process::id()));
    let _ = std::fs::remove_file(&loads);
    let test_once = module(
        "test_once.py",
        &format!(
            "with open({loads:?}, 'a') as loads:\n    loads.write('load\\n')\n\n\
             calls = []\n\n\
             def test_first():\n    calls.append(1)\n    assert calls == [1]\n\n\
             def test_second():\n    calls.append(2)\n    assert calls == [2]\n"
        ),
    );
    let kinds = kinds(&test_once, &["test_first", "test_second"]);
    let body = std::fs::read_to_string(&loads).expect("the body wrote its line");
    std::fs::remove_file(&loads).expect("the body wrote its line");
    assert_eq!(
        (kinds, body.as_str()),
        ([Kind::Passed, Kind::Passed].to_vec(), "load\n"),
        "the module's body runs once, in the zygote, for two of its tests, and the second \
         test does not see the list that the first test changed",
    );
}

#[test]
fn a_module_that_keeps_a_descriptor_or_a_shared_mapping_as_it_loads_runs_again_for_each_test() {
    // Each process that runs the body writes a line to `loads`. If each test's
    // process loads the module again, `loads` holds three lines.
    let ran = |name: &str, keeps: &str| {
        let loads = std::env::temp_dir().join(format!("purba-{name}-{}", std::process::id()));
        let _ = std::fs::remove_file(&loads);
        let test_keeps = module(
            &format!("test_{name}.py"),
            &format!(
                "import mmap\nimport os\n\n\
                 with open({loads:?}, 'a') as loads:\n    loads.write('load\\n')\n\n\
                 kept = {keeps}\n\n\
                 def test_first():\n    assert 1 == 1\n\n\
                 def test_second():\n    assert 2 == 2\n"
            ),
        );
        let kinds = kinds(&test_keeps, &["test_first", "test_second"]);
        let body = std::fs::read_to_string(&loads).expect("the body wrote its line");
        std::fs::remove_file(&loads).expect("the body wrote its line");
        (kinds, body)
    };
    let again = || ([Kind::Passed, Kind::Passed].to_vec(), "load\n".repeat(3));
    assert_eq!(
        [
            ran("opened", "open(os.devnull)"),
            ran("mapped", "mmap.mmap(-1, 1)")
        ],
        [again(), again()],
        "a zygote whose load leaves a file descriptor or a shared mapping ends, and the body \
         runs again in each test's process",
    );
}

#[test]
fn another_exception_gives_raised() {
    let test_raises = module(
        "test_raises.py",
        "def test_raises():\n    raise ValueError('no')\n",
    );
    assert_eq!(
        kinds(&test_raises, &["test_raises"]),
        [Kind::Raised {
            exception: "ValueError: no".to_owned(),
            whence: None,
        }],
        "Python's exception as text"
    );
}

/// The quote of `assert`, a failed `all()` or `any()`, with its `heading` and
/// its `items`.
fn items(assert: &str, heading: &str, items: &[&str]) -> Kind {
    Kind::Failed {
        asserts: vec![Quote {
            assert: assert.to_owned(),
            shown: Some(Shown::Items {
                heading: heading.to_owned(),
                items: items.iter().map(|&item| item.to_owned()).collect(),
            }),
        }],
    }
}

#[test]
fn a_failed_all_or_any_shows_a_heading_and_each_item_after_its_reading_closes() {
    let test_each = module(
        "test_each_items.py",
        concat!(
            "class Item:\n    def __repr__(self):\n",
            "        assert True\n        return 'Item()'\n\n",
            "def test_repr_asserts():\n    items = [Item()]\n",
            "    assert all(isinstance(i, int) for i in items)\n\n",
            "def test_one():\n    xs = [5]\n    assert all(x < 3 for x in xs)\n\n",
            "def test_reading():\n    ws = ['ab', 'c']\n",
            "    assert all(len(w) == 2 for w in ws)\n\n",
            "def test_any():\n    xs = ['a', 'b']\n    assert any(x == 'z' for x in xs)\n\n",
            "def test_any_empty():\n    xs = []\n    assert any(x == 'z' for x in xs)\n",
        ),
    );

    assert_eq!(
        results(
            &test_each,
            &[
                "test_repr_asserts",
                "test_one",
                "test_reading",
                "test_any",
                "test_any_empty"
            ]
        ),
        [
            Ok(items(
                "assert all(isinstance(i, int) for i in items)",
                "the first item that breaks  isinstance(i, int)",
                &["[0]  Item()"]
            )),
            Ok(items(
                "assert all(x < 3 for x in xs)",
                "the first item that breaks  x < 3",
                &["[0]  5"]
            )),
            Ok(items(
                "assert all(len(w) == 2 for w in ws)",
                "the first item that breaks  len(w) == 2",
                &["[1]  len(w)  1     w  'c'"]
            )),
            Ok(items(
                "assert any(x == 'z' for x in xs)",
                "none of 2 items holds  x == 'z'",
                &["[0]  'a'", "[1]  'b'"]
            )),
            Ok(items(
                "assert any(x == 'z' for x in xs)",
                "none of 0 items holds  x == 'z'",
                &[]
            )),
        ],
        "a repr that asserts runs after the reading; one item, a reading that is not the item, \
         each item of an any(), and an any() of no item"
    );
}

#[test]
fn a_failed_all_stops_at_its_first_item_that_breaks() {
    let test_stops = module(
        "test_all_stops.py",
        concat!(
            "class Item:\n    made = 0\n\n",
            "    def __init__(self, ok):\n        Item.made += 1\n        self.ok = ok\n\n",
            "    def __repr__(self):\n        return f'Item(made={Item.made})'\n\n",
            "def made(oks):\n    for ok in oks:\n        yield Item(ok)\n\n",
            "def test_stops():\n",
            "    assert all(item.ok is True for item in made([False, True, True]))\n",
        ),
    );

    assert_eq!(
        results(&test_stops, &["test_stops"]),
        [Ok(items(
            "assert all(item.ok is True for item in made([False, True, True]))",
            "the first item that breaks  item.ok is True",
            &["[0]  item.ok  False     item  Item(made=1)"]
        ))],
        "the reading made one item, as Python's own all() reads no item after the first that \
         breaks"
    );
}

#[test]
fn an_iterator_that_a_parameter_holds_is_not_one_that_the_act_made() {
    let test_input = module(
        "test_input_iterator.py",
        "def test_input(it=iter([1])):\n    assert list(it) == [1]\n",
    );

    assert_eq!(
        results(&test_input, &["test_input"]),
        [Ok(Kind::Passed)],
        "the default of a parameter is no iterator that the act made"
    );
}

#[test]
fn an_any_that_holds_stops_at_its_first_true_item() {
    let test_any = module(
        "test_any_stops.py",
        "def gen():\n    yield 1\n    yield 5\n    raise ValueError('read past the item')\n\n\
         def test_stops():\n    assert any(x == 5 for x in gen())\n",
    );

    assert_eq!(
        results(&test_any, &["test_stops"]),
        [Ok(Kind::Passed)],
        "an any() reads no item after the first that holds, as Python's own does"
    );
}

#[test]
fn a_lambda_of_a_check_binds_its_parameter() {
    let test_lambda = module(
        "test_lambda_bound.py",
        "def test_lambda():\n    y = iter([1])\n    xs = [1]\n    \
         assert all((lambda y: y)(x) == 1 for x in xs)\n",
    );

    assert_eq!(
        results(&test_lambda, &["test_lambda"]),
        [Ok(Kind::Passed)],
        "the parameter of a lambda is no name of the test's frame"
    );
}

#[test]
fn a_raise_names_the_innermost_frame_outside_the_standard_library() {
    let test_whence = module(
        "test_whence.py",
        concat!(
            "import json\n\n",
            "def helper():\n    raise KeyError('k')\n\n",
            "def gen():\n    yield 1\n    raise ValueError('boom')\n\n",
            "def test_helper():\n    helper()\n\n",
            "def test_generator():\n    list(gen())\n\n",
            "def test_library():\n    json.loads('{')\n\n",
            "def test_own_generator():\n    list(1 / x for x in [0])\n\n",
            "def test_own_line():\n    raise ValueError('no')\n\n",
            "import dataclasses\n\n@dataclasses.dataclass(frozen=True)\n",
            "class Point:\n    x: int\n\n",
            "def test_generated():\n    p = Point(1)\n    p.x = 2\n",
        ),
    );

    let frames: Vec<Option<String>> = kinds(
        &test_whence,
        &[
            "test_helper",
            "test_generator",
            "test_library",
            "test_own_generator",
            "test_own_line",
            "test_generated",
        ],
    )
    .into_iter()
    .map(|kind| match kind {
        Kind::Raised { whence, .. } => whence,
        other => panic!("each test raises: {other:?}"),
    })
    .collect();

    assert_eq!(
        frames,
        [
            Some("raised in helper() at test_whence.py:4".to_owned()),
            Some("raised inside the generator gen() at test_whence.py:8".to_owned()),
            None,
            None,
            None,
            None,
        ],
        "a helper and a generator are named; the standard library, a generator of the test, \
         the test's own line and code that the standard library generates are not"
    );
}

#[test]
fn a_name_that_is_not_callable_is_an_error() {
    let test_bound = module(
        "test_bound.py",
        "import collections\n\n\
         def test_bound():\n    pass\n\ntest_bound = 5\n\n\
         def test_deque():\n    pass\n\ntest_deque = collections.deque()\n",
    );
    let errors: Vec<String> = results(&test_bound, &["test_bound", "test_deque"])
        .into_iter()
        .map(|result| result.expect_err("an object that is not callable is not a test"))
        .collect();
    assert_eq!(
        errors,
        [
            "TypeError: 'int' object is not callable",
            "TypeError: 'collections.deque' object is not callable",
        ],
        "CPython's own text, which names a type by its full name, and no test's call ran"
    );
}

#[test]
fn a_module_that_fails_to_load_stops_with_its_error_and_runs_its_body_once() {
    let marker = std::env::temp_dir().join(format!("purba-fails-{}", std::process::id()));
    let loads = module(
        "test_fails.py",
        &format!(
            "with open({marker:?}, 'a') as marker:\n    marker.write('load\\n')\n\
             raise ValueError('load')\n\n\
             def test_one():\n    pass\n\ndef test_two():\n    pass\n"
        ),
    );
    let (load, ran) = through(&loads, &["test_one", "test_two"], &[]);
    let body = std::fs::read_to_string(&marker).expect("the body wrote the marker");
    std::fs::remove_file(&marker).expect("the marker goes");
    assert_eq!(
        (load, ran.len(), body.as_str()),
        (
            Err("project error: ValueError: load".to_owned()),
            0,
            "load\n"
        ),
        "the module stops with its error, no test runs, and its body ran once",
    );
}

#[test]
fn a_forked_child_exits_with_its_own_code() {
    let test_fork = module(
        "test_fork.py",
        "import os\n\n\
         def test_forks():\n    pid = os.fork()\n    {0: os._exit}.get(pid, int)(7)\n\
         \x20   _, status = os.waitpid(pid, 0)\n\
         \x20   assert os.waitstatus_to_exitcode(status) == 7\n\n\
         def test_forks_with_a_keyword():\n    pid = os.fork()\n\
         \x20   {0: os._exit}.get(pid, dict)(status=7)\n\
         \x20   _, status = os.waitpid(pid, 0)\n\
         \x20   assert os.waitstatus_to_exitcode(status) == 7\n",
    );
    assert_eq!(
        kinds(&test_fork, &["test_forks", "test_forks_with_a_keyword"]),
        [Kind::Passed, Kind::Passed],
        "a process that a test forks exits with the code that it gives os._exit",
    );
}

/// The words of an assert before the first expectation, at `line`.
fn before(line: usize) -> String {
    format!(
        "line {line}: an assert ran in the act; one test checks one state; \
         check this state in a test of its own"
    )
}

/// The line of a refused assert before the first expectation, at `line`.
fn asserts_before(line: usize) -> String {
    format!("[assert-before-expectation] {}", before(line))
}

#[test]
fn an_assert_before_the_first_expectation_is_refused_whatever_the_case_does_after_it() {
    // Each row: the test, its body, and the line of its first assert.
    let rows = [
        (
            "test_held_then_raise",
            "    assert 1 == 1\n    raise AssertionError('from a helper')\n",
            2,
        ),
        (
            "test_message_raises",
            "    assert 1 == 2, undefined_name\n    return\n",
            2,
        ),
        (
            "test_caught_then_raise",
            "    try:\n        assert 1 == 2\n    except AssertionError:\n        pass\n\
             \x20   raise ValueError('boom')\n",
            3,
        ),
        (
            "test_caught_then_return",
            "    try:\n        assert 1 == 2\n    except AssertionError:\n        pass\n",
            3,
        ),
        (
            "test_cleanup_fails",
            "    try:\n        assert 1 + 1 == 3\n    finally:\n        assert 2 + 2 == 5\n",
            3,
        ),
        (
            "test_caught_held_raise",
            "    try:\n        assert 1 == 2\n    except AssertionError:\n        pass\n\
             \x20   assert 2 == 2\n    raise AssertionError('from a helper')\n",
            3,
        ),
    ];
    for (name, body, line) in rows {
        let test = module(&format!("{name}.py"), &format!("def {name}():\n{body}"));
        assert_eq!(
            results(&test, &[name]),
            [Err(asserts_before(line))],
            "{name}: the first assert that ran is refused, ahead of a raise or a later assert"
        );
    }
}

#[test]
fn an_assert_of_a_helper_names_the_line_of_the_test_that_runs_it() {
    let test_reach = module(
        "test_reach.py",
        "def check(user):\n    if user:\n        assert user == 'ann'\n\n\
         def test_reach():\n    check('')\n    check('ann')\n    check('')\n    assert 1 == 1\n",
    );
    assert_eq!(
        results(&test_reach, &["test_reach"]),
        [Err(
            "[assert-before-expectation] line 7 reaches line 3 of check, \
             which ran an assert in the act; one test checks one state; \
             check this state in a test of its own"
                .to_owned()
        )],
        "line 6 reaches check first, and line 7 runs its assert"
    );
}

#[test]
fn an_assert_inside_a_reading_is_refused_whether_it_holds_or_not() {
    for (name, user) in [("test_holds", "ann"), ("test_fails", "bob")] {
        let test = module(
            &format!("{name}.py"),
            &format!(
                "def check(user):\n    assert user == 'ann'\n\n\
                 def {name}():\n    assert check('{user}') is None\n"
            ),
        );
        assert_eq!(
            results(&test, &[name]),
            [Err(
                "[assert-in-reading] line 5 reaches line 2 of check, which asserts inside a \
                  reading, and only an expectation asserts"
                    .to_owned()
            )],
            "{name}: execution refuses the assert of check, and does not read its result"
        );
    }
}

#[test]
fn an_assertion_error_before_any_assert_gives_raised() {
    let test_bare = module(
        "test_bare.py",
        "def test_bare():\n    raise AssertionError('no assert ran')\n",
    );
    assert_eq!(
        kinds(&test_bare, &["test_bare"]),
        [Kind::Raised {
            exception: "AssertionError: no assert ran".to_owned(),
            whence: None,
        }],
        "no assert ran, so the test raised"
    );
}

#[test]
fn the_message_of_an_expectation_is_never_evaluated() {
    let test_message = module(
        "test_expected_message.py",
        "def test_expected_message():\n    assert 1 == 2, undefined_name\n",
    );
    assert_eq!(
        kinds(&test_message, &["test_expected_message"]),
        [Kind::Failed {
            asserts: vec![shown("assert 1 == 2, undefined_name", "2", "1")]
        }],
        "the expectation did not hold, and its message never ran"
    );
}

#[test]
fn an_expectation_inside_a_checking_context_fails_and_an_assert_in_a_try_is_refused() {
    let test_cleanup = module(
        "test_cleanup_assert.py",
        "import contextlib\n\nopened = []\n\n\
         @contextlib.contextmanager\ndef no_leaks():\n    try:\n        yield\n\
         \x20   finally:\n        assert not opened, 'a handle leaked'\n\n\
         def test_inside_a_checking_context():\n    with no_leaks():\n\
         \x20       assert 1 + 1 == 3\n\n\
         def test_with_a_finally_check():\n    try:\n        assert 1 + 1 == 3\n\
         \x20   finally:\n        assert not opened\n",
    );
    assert_eq!(
        results(
            &test_cleanup,
            &[
                "test_inside_a_checking_context",
                "test_with_a_finally_check"
            ]
        ),
        [
            Ok(Kind::Failed {
                asserts: vec![shown("assert 1 + 1 == 3", "3", "2")],
            }),
            Err(asserts_before(18)),
        ],
        "the assert at the end of the with's body is an expectation, and its cleanup's assert \
         keeps its mark; the assert in the try runs before any expectation"
    );
}

#[test]
fn a_with_whose_cleanup_raises_fails_and_names_the_with() {
    let test_with = module(
        "test_with_cleanup.py",
        "import contextlib\n\nopened = ['a handle']\n\n\
         @contextlib.contextmanager\ndef no_leaks():\n    yield\n\
         \x20   assert opened == [], 'a handle leaked'\n\n\
         def test_cleanup():\n    with no_leaks():\n        total = 1\n\
         \x20   assert total == 1\n",
    );
    assert_eq!(
        kinds(&test_with, &["test_cleanup"]),
        [Kind::Failed {
            asserts: vec![Quote {
                assert: "the cleanup of the with at line 11 raised AssertionError: a handle leaked"
                    .to_owned(),
                shown: None,
            }],
        }],
        "the cleanup ran before the first expectation, and its assert keeps its mark"
    );
}

/// Python that finds `PyO3`'s `PanicException`, which no module exports.
const PANIC_EXCEPTION: &str = "def panic_exception():\n\
    \x20   pending = [BaseException]\n\
    \x20   while pending:\n\
    \x20       kind = pending.pop()\n\
    \x20       if kind.__module__ == 'pyo3_runtime' and kind.__name__ == 'PanicException':\n\
    \x20           return kind\n\
    \x20       pending.extend(kind.__subclasses__())\n\
    \x20   raise LookupError('no PanicException')\n\n";

#[test]
fn purbas_own_panic_exception_gives_an_internal_error_and_the_next_test_runs() {
    let test_panic = module(
        "test_panic_exception.py",
        &format!(
            "{PANIC_EXCEPTION}\
             def test_one():\n    raise panic_exception()('raised by the test')\n\n\
             def test_two():\n    assert True\n\n\
             test_three = 5\n"
        ),
    );
    let (load, out) = through(&test_panic, &["test_one", "test_two", "test_three"], &[]);
    load.expect("the module loads");
    let results: Vec<Result<Kind, String>> = out
        .into_iter()
        .map(|(result, _)| result.map_err(|error| error.line()))
        .collect();
    assert_eq!(
        results,
        [
            Err("internal error: execution: raised by the test".to_owned()),
            Ok(Kind::Passed),
            Err("project error: TypeError: 'int' object is not callable".to_owned()),
        ],
        "the panic that crosses the call is an internal error of execution, the next test \
         passes, and a project error names no part"
    );
}

/// The words, the check and the reason of each warning that a run gave.
type Warned = Vec<(String, String, String)>;

/// The outcome or the error of each of `functions`, each run under
/// `suppressions`, beside the warnings of its run.
fn suppressed_runs(
    module: &Module,
    functions: &[&str],
    suppressions: &[(&str, &str)],
) -> Vec<(Result<Kind, String>, Warned)> {
    let (load, out) = through(module, functions, suppressions);
    load.expect("the module loads");
    out.into_iter()
        .map(|(result, suppressed)| {
            let warned = suppressed
                .warnings
                .iter()
                .map(|warning| {
                    (
                        warning.check.clone(),
                        warning.words.clone(),
                        warning.reason.clone(),
                    )
                })
                .collect();
            (result.map_err(|error| error.to_string()), warned)
        })
        .collect()
}

/// One warning of `check`, with its `words` and its `reason`.
fn warned(check: &str, words: &str, reason: &str) -> Warned {
    vec![(check.to_owned(), words.to_owned(), reason.to_owned())]
}

#[test]
fn a_suppressed_assert_before_the_first_expectation_gives_the_outcome_without_the_check() {
    let test_act = module(
        "test_act_suppressed.py",
        "def test_holds():\n    data = 1\n    assert data == 1\n    got = data + 1\n    \
         assert got == 2\n\n\
         def test_fails():\n    data = 1\n    assert data == 3\n    got = data + 1\n    \
         assert got == 2\n\n\
         def test_plain():\n    got = 1\n    assert got == 1\n",
    );

    let runs = suppressed_runs(
        &test_act,
        &["test_holds", "test_fails", "test_plain"],
        &[("assert-before-expectation", "the act checks its input")],
    );

    assert_eq!(
        runs,
        [
            (
                Ok(Kind::Passed),
                warned(
                    "assert-before-expectation",
                    &before(3),
                    "the act checks its input"
                )
            ),
            (
                Ok(Kind::Failed {
                    asserts: vec![Quote {
                        assert: "assert data == 3".to_owned(),
                        shown: None,
                    }],
                }),
                warned(
                    "assert-before-expectation",
                    &before(9),
                    "the act checks its input"
                )
            ),
            (Ok(Kind::Passed), Vec::new()),
        ],
        "the case passes, or fails on the act's assert, with a warning; \
         a case that breaks no check gives none"
    );
}

#[test]
fn a_suppressed_path_or_swallowed_raise_gives_the_outcome_without_the_check() {
    let test_paths = module(
        "test_paths_suppressed.py",
        "import contextlib\n\n\n\
         def test_branch():\n    x = 1\n    if x == 2:\n        x = 3\n    assert x == 1\n\n\n\
         def test_swallow():\n    x = 1\n    with contextlib.suppress(ValueError):\n        \
         raise ValueError(\"x\")\n        x = 2\n    assert x == 1\n",
    );

    let runs = suppressed_runs(
        &test_paths,
        &["test_branch", "test_swallow"],
        &[
            ("second-path", "the branch depends on the platform"),
            ("swallowed-raise", "the raise is the act"),
        ],
    );

    assert_eq!(
        runs,
        [
            (
                Ok(Kind::Passed),
                warned(
                    "second-path",
                    "line 6 went one way only, and the lines before the first expectation \
                     take one path; line 7 did not run, and the lines before the first \
                     expectation take one path",
                    "the branch depends on the platform"
                )
            ),
            (
                Ok(Kind::Passed),
                warned(
                    "swallowed-raise",
                    "the with at line 13 swallowed a raise, and line 15 did not run",
                    "the raise is the act"
                )
            ),
        ],
        "each case passes on its expectation, with one warning for its check"
    );
}

#[test]
fn a_raise_in_a_block_inside_a_swallowing_with_names_the_next_line_at_any_depth() {
    let test_nested = module(
        "test_nested_swallow.py",
        "import contextlib\n\n\n\
         def test_nested():\n    seen = []\n    with contextlib.suppress(ValueError):\n        \
         with contextlib.nullcontext():\n            int(\"x\")\n            seen.append(1)\n    \
         assert seen == []\n",
    );

    let runs = suppressed_runs(
        &test_nested,
        &["test_nested"],
        &[("swallowed-raise", "the raise is the act")],
    );

    assert_eq!(
        runs,
        [(
            Ok(Kind::Passed),
            warned(
                "swallowed-raise",
                "the with at line 6 swallowed a raise, and line 9 did not run",
                "the raise is the act"
            )
        )],
        "the line that did not run is the next statement at any depth of the with's body, \
         inside the nested with"
    );
}

#[test]
fn a_test_that_a_later_def_binds_again_watches_the_paths_of_that_def() {
    let twice = module(
        "test_twice_paths.py",
        "def test_twice():\n    assert 1 == 1\n\n\n\
         def test_twice():\n    x = 1\n    if x == 2:\n        x = 3\n    assert x == 1\n",
    );

    let runs = suppressed_runs(&twice, &["test_twice"], &[]);

    assert_eq!(
        runs,
        [(
            Err(
                "[second-path] line 7 went one way only, and the lines before the first \
                 expectation take one path; [second-path] line 8 did not run, and the lines \
                 before the first expectation take one path"
                    .to_owned()
            ),
            Vec::new()
        )],
        "the second def binds the name, so the case watches its lines before its own first \
         expectation, and not before the expectation of the first def"
    );
}

#[test]
fn a_check_that_reads_an_iterator_is_refused_unless_a_suppression_reaches_it() {
    let test_iterator = module(
        "test_iterator.py",
        "def test_iterator():\n    it = iter([1, 2])\n    assert list(it) == [1, 2]\n\n\
         def test_list():\n    rows = [1, 2]\n    assert list(iter(rows)) == [1, 2]\n",
    );
    let words = "line 3 reads it, an iterator that one reading empties; make it a list in the act";

    let refused = suppressed_runs(&test_iterator, &["test_iterator", "test_list"], &[]);
    let suppressed = suppressed_runs(
        &test_iterator,
        &["test_iterator"],
        &[("iterator-read", "the reader yields each row once")],
    );

    assert_eq!(
        refused,
        [
            (Err(format!("[iterator-read] {words}")), Vec::new()),
            (Ok(Kind::Passed), Vec::new()),
        ],
        "a name of the test that holds an iterator is refused; an iterator that the check \
         makes is not"
    );
    assert_eq!(
        suppressed,
        [(
            Ok(Kind::Passed),
            warned("iterator-read", words, "the reader yields each row once")
        )],
        "a suppression turns the fault into a warning, and the case reads the iterator once"
    );
}

/// A module whose tests read only inputs that no act can change, or read more.
const IMMUTABLE: &str = r"import os
from collections import namedtuple

from purba import use

TABLE = {'Foo_Bar': 'foo_bar'}
Point = namedtuple('Point', 'x y')


class Name(str):
    pass


def made():
    return 'Foo_Bar'


def max(*args):
    return 0


def test_lower(decl='Foo_Bar'):
    assert decl.lower() == 'foo_bar'


def test_len(decl='Foo_Bar'):
    assert len(decl) == 7


def test_isinstance(decl='Foo_Bar'):
    assert isinstance(decl, str)


def test_pair(pair=('a', ('b', 1))):
    assert pair == ('a', ('b', 1))


def test_empty(empty=()):
    assert empty == ()


def test_bytes(data=b'x'):
    assert data == b'x'


def test_int(count=7):
    assert count == 7


def test_float(share=0.5):
    assert share == 0.5


def test_bool(flag=True):
    assert flag is True


def test_none(value=None):
    assert value is None


def test_classes(word='ab', count=2):
    assert word * count == 'abab'


def test_eval(code='1 + 2'):
    assert eval(code) == 3


def test_second(decl='Foo_Bar'):
    got = decl.lower()
    assert got == 'foo_bar'
    assert decl == 'Foo_Bar'


def test_rows(rows=['a']):
    assert rows == ['a']


def test_held(pair=('a', ['b'])):
    assert pair == ('a', ['b'])


def test_deep(pair=('a', ('b', ['c']))):
    assert pair == ('a', ('b', ['c']))


def test_frozenset(items=frozenset({'a'})):
    assert items == {'a'}


def test_complex(z=1j):
    assert z == 1j


def test_mixed(decl='Foo_Bar', rows=['a']):
    assert rows + [decl] == ['a', 'Foo_Bar']


def test_act(decl='Foo_Bar'):
    got = decl.lower()
    assert got + decl == 'foo_barFoo_Bar'


def test_table(decl='Foo_Bar'):
    assert TABLE[decl] == 'foo_bar'


def test_shadow(decl='Foo_Bar'):
    assert max(decl) == 0


def test_local(decl='Foo_Bar'):
    len = str.lower
    assert len(decl) == 'foo_bar'


def test_again(decl=' Foo_Bar '):
    decl = decl.strip()
    assert decl == 'Foo_Bar'


def test_both(decl=' Foo_Bar ', tail='!'):
    decl = decl.strip()
    assert decl + tail == 'Foo_Bar!'


def test_open(path=os.devnull):
    assert open(path).read() == ''


def test_subclass(decl=Name('Foo_Bar')):
    assert decl == 'Foo_Bar'


def test_point(point=Point(1, 2)):
    assert point == (1, 2)


def test_fixture(decl=use(made)):
    assert decl == 'Foo_Bar'


def test_wrong(decl='Foo_Bar'):
    assert decl.lower() == 'foo_baz'


def test_first(decl='Foo_Bar'):
    it = iter([1])
    assert decl == 'Foo_Bar'
    assert list(it) == [1]


def test_later(decl='Foo_Bar'):
    it = iter([1])
    assert list(it) == [1]
    assert decl == 'Foo_Bar'
";

/// The words of the fault of an expectation at `line` that reads only the
/// input `name`, whose value is `a`, its class after its article.
fn immutable(line: usize, name: &str, a: &str) -> String {
    format!("line {line} reads {name}, {a} that no act can change; read what the act made")
}

#[test]
fn each_row_of_the_table_of_immutable_input_gives_its_case() {
    with_the_kit();
    let test_immutable = module("test_immutable.py", IMMUTABLE);
    let refused = |line, name, a| Err(format!("[immutable-input] {}", immutable(line, name, a)));

    assert_eq!(
        results(
            &test_immutable,
            &[
                "test_lower",
                "test_len",
                "test_isinstance",
                "test_pair",
                "test_empty",
                "test_bytes",
                "test_int",
                "test_float",
                "test_bool",
                "test_none",
                "test_classes",
                "test_eval",
                "test_second",
                "test_rows",
                "test_held",
                "test_deep",
                "test_frozenset",
                "test_complex",
                "test_mixed",
                "test_act",
                "test_table",
                "test_shadow",
                "test_local",
                "test_again",
                "test_both",
            ]
        ),
        [
            refused(23, "decl", "a str"),
            refused(27, "decl", "a str"),
            refused(31, "decl", "a str"),
            refused(35, "pair", "a tuple"),
            refused(39, "empty", "a tuple"),
            refused(43, "data", "a bytes"),
            refused(47, "count", "an int"),
            refused(51, "share", "a float"),
            refused(55, "flag", "a bool"),
            refused(59, "value", "a NoneType"),
            refused(63, "word", "a str"),
            refused(67, "code", "a str"),
            refused(73, "decl", "a str"),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
        ],
        "an expectation, the first of its test or a later one, whose each input holds a str, \
         bytes, an int, a float, a bool, None, or a tuple of such values, is refused, and the \
         line names its first input in source order; len, isinstance and eval are no read. A \
         list at any depth, a frozenset, a complex, a name of the act, a name of the module, a \
         builtin that the test or its module binds, and a parameter that the body binds again \
         each free the expectation, beside an input too"
    );
    let opened = results(&test_immutable, &["test_open"]);
    assert!(
        matches!(
            opened.as_slice(),
            [Err(words)] if words.starts_with(
                "[unexpected-warning] line 129 gave ResourceWarning: unclosed file"
            ) && !words.contains("immutable-input")
        ),
        "open reads a file that the act can change, so it frees the expectation, and the file \
         that it leaves open warns: {opened:?}"
    );
}

#[test]
fn a_subclass_and_an_input_that_a_fixture_builds_are_refused_too() {
    with_the_kit();
    let test_immutable = module("test_immutable.py", IMMUTABLE);

    assert_eq!(
        results(
            &test_immutable,
            &["test_subclass", "test_point", "test_fixture"]
        ),
        [
            Err(format!(
                "[immutable-input] {}",
                immutable(133, "decl", "a Name")
            )),
            Err(format!(
                "[immutable-input] {}",
                immutable(137, "point", "a Point")
            )),
            Err(format!(
                "[immutable-input] {}",
                immutable(141, "decl", "a str")
            )),
        ],
        "a subclass of str or of tuple counts, under its own name, and so does a value that a \
         fixture built, as purba judges the value at the reading"
    );
}

#[test]
fn a_suppression_of_immutable_input_turns_its_fault_into_a_warning_and_keeps_the_verdict() {
    with_the_kit();
    let test_immutable = module("test_immutable.py", IMMUTABLE);
    let reason = "the table pins str.lower";

    assert_eq!(
        suppressed_runs(
            &test_immutable,
            &["test_lower", "test_wrong"],
            &[("immutable-input", reason)]
        ),
        [
            (
                Ok(Kind::Passed),
                warned("immutable-input", &immutable(23, "decl", "a str"), reason)
            ),
            (
                Ok(Kind::Failed {
                    asserts: vec![shown(
                        "assert decl.lower() == 'foo_baz'",
                        "'foo_baz'",
                        "'foo_bar'"
                    )]
                }),
                warned("immutable-input", &immutable(145, "decl", "a str"), reason)
            ),
        ],
        "a suppression turns the fault into a warning, and purba still reads the expectation, \
         so a wrong expected value fails its case"
    );
}

#[test]
fn the_fault_that_a_reading_meets_first_gives_the_line_of_the_case() {
    with_the_kit();
    let test_immutable = module("test_immutable.py", IMMUTABLE);

    assert_eq!(
        results(&test_immutable, &["test_first", "test_later"]),
        [
            Err(format!(
                "[immutable-input] {}",
                immutable(150, "decl", "a str")
            )),
            Err(
                "[iterator-read] line 156 reads it, an iterator that one reading empties; \
                 make it a list in the act"
                    .to_owned()
            ),
        ],
        "immutable-input sits in row 3 beside iterator-read, and the fault of the first \
         expectation that a reading met gives the line"
    );
}

#[test]
fn a_check_of_the_run_names_itself_in_brackets_and_a_suppression_does_not_reach_another() {
    let test_hook = module(
        "test_hook_after_act.py",
        "import threading\n\n\n\
         def test_hook():\n    data = 1\n    assert data == 1\n    \
         threading.excepthook = print\n    assert data == 1\n\n\n\
         def test_branch():\n    x = 1\n    if x == 2:\n        x = 3\n    assert x == 1\n\n\n\
         def test_none():\n    print('only logs')\n",
    );

    let runs = suppressed_runs(
        &test_hook,
        &["test_hook", "test_branch", "test_none"],
        &[
            ("assert-before-expectation", "the act checks its input"),
            ("hook-replaced", "no suppression reaches it"),
            ("no-expectation", "no suppression reaches it"),
        ],
    );

    assert_eq!(
        runs,
        [
            (
                Err("[hook-replaced] line 7 replaced threading.excepthook, \
                     and a test keeps purba's hooks"
                    .to_owned()),
                warned(
                    "assert-before-expectation",
                    &before(6),
                    "the act checks its input"
                )
            ),
            (
                Err(
                    "[second-path] line 13 went one way only, and the lines before the first \
                     expectation take one path; [second-path] line 14 did not run, and the \
                     lines before the first expectation take one path"
                        .to_owned()
                ),
                Vec::new()
            ),
            (
                Err("[no-expectation] no expectation stated".to_owned()),
                Vec::new()
            ),
        ],
        "a fault of the form after a suppressed one still refuses; each clause names its check; \
         a check that no suppression reaches refuses whatever the run is handed"
    );
}

#[test]
fn a_case_judges_its_suppressions_only_when_it_reads_the_paths() {
    let test_judged = module(
        "test_judged.py",
        "def test_holds():\n    value = 1\n    assert value == 1\n\n\n\
         def test_fails():\n    value = 1\n    assert value == 2\n\n\n\
         def test_raises():\n    value = int(\"x\")\n    assert value == 1\n\n\n\
         def test_form():\n    value = 1\n    assert value == 1\n    value = 2\n    \
         assert value == 2\n",
    );

    let functions = ["test_holds", "test_fails", "test_raises", "test_form"];
    let (load, out) = through(
        &test_judged,
        &functions,
        &[("second-path", "the act branches")],
    );
    load.expect("the module loads");
    let judged: Vec<_> = functions
        .into_iter()
        .zip(out)
        .map(|(function, (result, suppressed))| {
            (
                function,
                result.is_ok(),
                suppressed.judged,
                suppressed.warnings.len(),
            )
        })
        .collect();

    assert_eq!(
        judged,
        [
            ("test_holds", true, true, 0),
            ("test_fails", true, true, 0),
            ("test_raises", true, false, 0),
            ("test_form", false, false, 0),
        ],
        "a case that passed or failed on its expectations read the paths; \
         a raise or a fault of the form stops before"
    );
}

#[test]
fn a_try_of_one_path_whose_statement_does_not_raise_fails_and_shows_each_failed_expectation() {
    let test_try = module(
        "test_try.py",
        "def test_missed():\n    seen = []\n    try:\n        int('1')\n\
         \x20   except ValueError:\n        seen.append(1)\n    assert seen == [1]\n\n\
         def test_missed_held():\n    seen = []\n    try:\n        int('1')\n\
         \x20   except ValueError:\n        seen.append(1)\n    assert seen == []\n\n\
         def test_raised():\n    seen = []\n    try:\n        int('x')\n\
         \x20   except ValueError:\n        seen.append(1)\n    assert seen == [1]\n",
    );
    let missed = |line: usize| Quote {
        assert: format!(
            "the try at line {line} expects ValueError, and the statement did not raise it"
        ),
        shown: None,
    };
    assert_eq!(
        results(
            &test_try,
            &["test_missed", "test_missed_held", "test_raised"]
        ),
        [
            Ok(Kind::Failed {
                asserts: vec![missed(3), shown("assert seen == [1]", "[1]", "[]")],
            }),
            Ok(Kind::Failed {
                asserts: vec![missed(11)],
            }),
            Ok(Kind::Passed),
        ],
        "the missed try comes first, then each expectation that did not hold; the lines of \
         its except that did not run are no fault; a statement that raises passes"
    );
}

#[test]
fn an_act_that_changes_the_warning_filters_is_refused_and_one_that_keeps_them_runs() {
    let test_filters = module(
        "test_filters.py",
        "import warnings\n\n\
         def test_filter():\n    warnings.simplefilter('ignore')\n    assert 1 == 1\n\n\
         def test_caught():\n    with warnings.catch_warnings():\n\
         \x20       warnings.simplefilter('error')\n    assert 1 == 1\n\n\
         def test_kept():\n    with warnings.catch_warnings(record=True) as seen:\n\
         \x20       warnings.warn('old', UserWarning)\n    assert len(seen) == 1\n",
    );
    let replaced = |line: usize| {
        Err(format!(
            "[hook-replaced] line {line} replaced the warning filters, \
             and a test keeps the filters that the run began with"
        ))
    };
    assert_eq!(
        results(&test_filters, &["test_kept", "test_filter", "test_caught"]),
        [Ok(Kind::Passed), replaced(4), replaced(9)],
        "catch_warnings with no filter keeps them; a filter that the act adds is refused, also \
         inside catch_warnings, which puts the filters back before the first expectation. \
         purba does not put a refused case's filters back, since each case runs in a \
         process of its own"
    );
}

#[test]
fn a_function_of_the_test_module_that_c_code_calls_back_takes_any_path() {
    let test_callback = module(
        "test_callback.py",
        "def key(x):\n    if x < 0:\n        return -x\n    return x\n\n\
         def test_sorted():\n    got = sorted([3, 1, 2], key=key)\n    assert got == [1, 2, 3]\n\n\
         def test_by_name():\n    got = key(1)\n    assert got == 1\n",
    );
    let path = "the lines before the first expectation take one path";
    assert_eq!(
        results(&test_callback, &["test_sorted", "test_by_name"]),
        [
            Ok(Kind::Passed),
            Err(format!(
                "[second-path] line 11 reaches line 2 of key, which went one way only, \
                 and {path}; [second-path] line 11 reaches line 3 of key, which did not run, \
                 and {path}"
            )),
        ],
        "sorted calls key, so its paths are free; the test calls key by name, so its \
         paths keep the rule"
    );
}

#[test]
fn a_method_that_the_interpreter_calls_for_an_operator_takes_any_path() {
    let test_eq = module(
        "test_eq.py",
        "class Point:\n    def __init__(self, x):\n        self.x = x\n\n\
         \x20   def __eq__(self, other):\n        if isinstance(other, Point):\n\
         \x20           return self.x == other.x\n        return NotImplemented\n\n\
         def test_eq():\n    got = Point(1) == Point(1)\n    assert got is True\n",
    );
    assert_eq!(
        results(&test_eq, &["test_eq"]),
        [Ok(Kind::Passed)],
        "the test calls Point by name, which runs __init__; == calls __eq__, and no call names it"
    );
}

#[test]
fn the_refused_line_of_another_try_ends_with_the_shape_of_a_try_of_one_path() {
    let test_else = module(
        "test_else.py",
        "def test_else():\n    seen = []\n    try:\n        seen.append(1)\n\
         \x20   except ValueError:\n        seen.append(2)\n    else:\n        seen.append(3)\n\
         \x20   for name in []:\n        print(name)\n    assert seen == [1, 3]\n",
    );
    let path = "the lines before the first expectation take one path";
    let shape = "a try of one path holds one statement and one except SomeError:, \
                 with no else and no finally";
    assert_eq!(
        results(&test_else, &["test_else"]),
        [Err(format!(
            "[second-path] line 5 did not run, and {path}; [second-path] line 6 did not run, \
             and {path}; [second-path] line 10 did not run, and {path}; {shape}"
        ))],
        "the shape comes once, after every fault, though the last fault lies outside the try"
    );
}

#[test]
fn a_test_that_carries_the_reason_of_skip_if_is_skipped_and_never_called() {
    // A call of either test writes its name to `called`.
    let called = std::env::temp_dir().join(format!("purba-skip-{}", std::process::id()));
    let _ = std::fs::remove_file(&called);
    let test_skip = module(
        "test_skip.py",
        &format!(
            "def test_off():\n    with open({called:?}, 'a') as calls:\n        \
             calls.write('off\\n')\n    assert 1 == 1\n\n\
             test_off.__purba_skip__ = 'needs a POSIX pipe'\n\n\
             def test_on():\n    with open({called:?}, 'a') as calls:\n        \
             calls.write('on\\n')\n    assert 1 == 1\n\n\
             test_on.__purba_skip__ = True\n"
        ),
    );

    let kinds = kinds(&test_skip, &["test_off", "test_on"]);
    let calls = std::fs::read_to_string(&called).unwrap_or_default();
    let _ = std::fs::remove_file(&called);

    assert_eq!(
        kinds,
        [
            Kind::Skipped {
                reason: "needs a POSIX pipe".to_owned()
            },
            Kind::Passed,
        ],
        "a str in the attribute skips the case with that reason, and any other value runs it"
    );
    assert_eq!(calls, "on\n", "the skipped test is never called");
}

/// Puts the kit in `sys.modules` as `purba`, where the wheel's package puts it,
/// so that a module of a test imports `raises` and `warns`. A zygote forks
/// this process, so each case finds it there.
fn with_the_kit() {
    attach(|_| {
        Python::attach(|py| {
            let purba = PyModule::new(py, "purba").expect("Python makes a module");
            purba_kit::add(&purba).expect("the module takes each piece");
            py.import("sys")
                .and_then(|sys| sys.getattr("modules"))
                .and_then(|modules| modules.set_item("purba", purba))
                .expect("sys.modules takes the kit");
        });
    });
}

/// A module whose tests expect a raise or a warning by a piece of the kit.
const PIECES: &str = "from purba import raises, warns\nimport warnings\n\n\n\
    def test_missed():\n    with raises(KeyError, match='k'):\n        int('1')\n\
    \x20   assert 1 == 2\n\n\n\
    def test_other_message():\n    with raises(ValueError, match='^nope$'):\n\
    \x20       int('x')\n    assert 1 == 2\n\n\n\
    def test_other_type():\n    with raises(KeyError, match='k'):\n        int('x')\n\
    \x20   assert 1 == 1\n\n\n\
    def test_held():\n    with raises(ValueError, match='invalid') as caught:\n\
    \x20       int('x')\n\
    \x20   assert str(caught.value) == \"invalid literal for int() with base 10: 'x'\"\n\n\n\
    def test_two():\n    seen = []\n    with raises(ValueError, match='invalid'):\n\
    \x20       int('x')\n        seen.append(1)\n    assert seen == []\n\n\n\
    def test_after():\n    seen = []\n    with raises(ValueError, match='invalid'):\n\
    \x20       int('x')\n    seen.append(1)\n    assert seen == [1]\n\n\n\
    def test_warned():\n    with warns(DeprecationWarning, match='^old$') as caught:\n\
    \x20       warnings.warn('old', DeprecationWarning)\n\
    \x20   assert str(caught.value) == 'old'\n\n\n\
    def test_not_warned():\n    with warns(DeprecationWarning, match='^old$'):\n\
    \x20       int('1')\n    assert 1 == 2\n\n\n\
    def test_only():\n    with raises(ValueError, match='invalid'):\n        int('x')\n\n\n\
    def test_piece_after_piece():\n    with raises(ValueError, match='invalid'):\n\
    \x20       int('x')\n    with raises(ValueError, match='invalid'):\n        int('y')\n\
    \x20   assert 1 == 1\n\n\n\
    def test_warns_raise():\n    with warns(DeprecationWarning, match='^old$'):\n\
    \x20       int('x')\n    assert 1 == 1\n\n\n\
    def test_filter_inside():\n    with warns(UserWarning, match='^loud$'):\n\
    \x20       warnings.simplefilter('ignore')\n    assert 1 == 1\n\n\n\
    def test_after_warns():\n    seen = []\n\
    \x20   with warns(DeprecationWarning, match='^old$'):\n\
    \x20       warnings.warn('old', DeprecationWarning)\n    seen.append(1)\n\
    \x20   assert seen == [1]\n\n\n\
    def test_inner_missed():\n    with warns(DeprecationWarning, match='^old$'):\n\
    \x20       with raises(KeyError, match='k'):\n\
    \x20           warnings.warn('old', DeprecationWarning)\n\n\n\
    def test_outer_missed():\n    with warns(DeprecationWarning, match='^old$'):\n\
    \x20       with raises(KeyError, match='k'):\n            raise KeyError('k')\n";

/// The quote of a piece that failed, in `words`.
fn piece_failed(words: &str) -> Result<Kind, String> {
    Ok(Kind::Failed {
        asserts: vec![Quote {
            assert: words.to_owned(),
            shown: None,
        }],
    })
}

/// The words of the line at `line` that ran after the raises at `piece`.
fn after_piece(line: usize, piece: usize) -> String {
    format!(
        "line {line} ran after the raises at line {piece}, and a raises or a warns ends the act"
    )
}

#[test]
fn a_piece_that_fails_gives_its_line_and_ends_the_case_and_one_that_holds_lets_it_read_on() {
    with_the_kit();
    let test_pieces = module("test_pieces.py", PIECES);
    let int_x = "ValueError: invalid literal for int() with base 10: 'x'";

    let ran = results(
        &test_pieces,
        &[
            "test_missed",
            "test_other_message",
            "test_other_type",
            "test_held",
            "test_two",
            "test_after",
            "test_warned",
            "test_not_warned",
            "test_only",
            "test_piece_after_piece",
            "test_warns_raise",
            "test_filter_inside",
            "test_after_warns",
            "test_inner_missed",
            "test_outer_missed",
        ],
    );

    assert_eq!(
        ran,
        [
            piece_failed(
                "the raises at line 6 expects KeyError matching 'k', \
                 and the statement did not raise it"
            ),
            piece_failed(
                "the raises at line 12 expects ValueError matching '^nope$', \
                 and it raised \"invalid literal for int() with base 10: 'x'\""
            ),
            Ok(Kind::Raised {
                exception: int_x.to_owned(),
                whence: None,
            }),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Err(format!("[act-after-piece] {}", after_piece(41, 39))),
            Ok(Kind::Passed),
            piece_failed(
                "the warns at line 52 expects DeprecationWarning matching '^old$', \
                 and the statement did not warn it"
            ),
            Ok(Kind::Passed),
            Err(format!("[act-after-piece] {}", after_piece(65, 63))),
            Ok(Kind::Raised {
                exception: int_x.to_owned(),
                whence: None,
            }),
            Err("[hook-replaced] line 78 replaced the warning filters, \
                 and a test keeps the filters that the run began with"
                .to_owned()),
            Err("[act-after-piece] line 86 ran after the warns at line 84, \
                 and a raises or a warns ends the act"
                .to_owned()),
            piece_failed(
                "the raises at line 92 expects KeyError matching 'k', \
                 and the statement did not raise it"
            ),
            piece_failed(
                "the warns at line 97 expects DeprecationWarning matching '^old$', \
                 and the statement did not warn it"
            ),
        ],
        "a piece that fails ends the case with its line, and the assert after it never reads; \
         a raise of another type goes on, also through a warns; a piece that holds is a check \
         that ran, and its verdict wins over the raise it swallowed before a second statement; \
         a line or a piece after a piece is a fault, which names the warns too; the filters \
         that a warns sets are its own, and a filter that the test sets inside it is not; a \
         raises that fails inside a warns gives its own line, and a warns that fails around a \
         raises that held gives its line"
    );
}

/// A module whose helpers enter a piece of the kit.
const HELPER_PIECES: &str = "from purba import raises, use, warns\nimport contextlib\n\
    import warnings\n\n\n\
    class Closed(Exception):\n    pass\n\n\n\
    def expect_closed():\n    with raises(Closed):\n\
    \x20       raise Closed('the shop is closed')\n\n\n\
    def expect_old():\n    with warns(DeprecationWarning, match='^old$'):\n\
    \x20       warnings.warn('old', DeprecationWarning)\n\n\n\
    def expect_missed():\n    with raises(KeyError, match='k'):\n        int('1')\n\n\n\
    def refuses():\n    with raises(Closed, match='closed'):\n\
    \x20       raise Closed('the shop is closed')\n    return True\n\n\n\
    def calm():\n    with contextlib.nullcontext(1) as one:\n        return one\n\n\n\
    def pieced():\n    with raises(Closed, match='closed'):\n\
    \x20       raise Closed('the shop is closed')\n    return 'shop'\n\n\n\
    class Shop:\n    def __enter__(self):\n        return self\n\n\
    \x20   def __exit__(self, *exc):\n        expect_closed()\n        return False\n\n\n\
    def test_raises():\n    expect_closed()\n    assert 1 == 1\n\n\n\
    def test_warns():\n    expect_old()\n    assert 1 == 1\n\n\n\
    def test_missed():\n    expect_missed()\n    assert 1 == 1\n\n\n\
    def test_reading():\n    assert refuses() is True\n\n\n\
    def test_calm():\n    got = calm()\n    expect_old()\n    assert got == 1\n\n\n\
    def test_fixture(shop=use(pieced)):\n    got = shop.upper()\n    expect_old()\n\
    \x20   assert got == 'SHOP'\n\n\n\
    def test_cleanup():\n    with Shop():\n        got = 1\n    expect_old()\n\
    \x20   assert got == 1\n\n\n\
    import threading\n\n\n\
    def test_thread():\n    thread = threading.Thread(target=expect_closed)\n\
    \x20   thread.start()\n    thread.join()\n    expect_old()\n    got = 1\n\
    \x20   assert got == 1\n\n\n\
    seen = []\n\n\n\
    def refused_alone():\n    if not seen:\n        with raises(Closed, match='closed'):\n\
    \x20           raise Closed('the shop is closed')\n    return True\n\n\n\
    def test_alone():\n    expect_old()\n    assert seen.append(1) is None\n\
    \x20   assert refused_alone() is True\n";

/// The words of the `piece` at `line` of `helper`, which line `reaches` of the
/// test reaches before the first expectation.
fn in_a_helper(reaches: usize, piece: &str, line: usize, helper: &str) -> String {
    format!(
        "line {reaches} reaches the {piece} at line {line} of {helper}, \
         and a raises or a warns sits in the test's body"
    )
}

#[test]
fn a_piece_that_a_helper_enters_is_refused_in_the_act_and_in_a_reading() {
    with_the_kit();
    let test_helper = module("test_helper_pieces.py", HELPER_PIECES);

    assert_eq!(
        results(
            &test_helper,
            &["test_raises", "test_warns", "test_missed", "test_reading"],
        ),
        [
            Err(format!(
                "[piece-in-helper] {}",
                in_a_helper(52, "raises", 11, "expect_closed")
            )),
            Err(format!(
                "[piece-in-helper] {}",
                in_a_helper(57, "warns", 16, "expect_old")
            )),
            Err(format!(
                "[piece-in-helper] {}",
                in_a_helper(62, "raises", 21, "expect_missed")
            )),
            Err(
                "[piece-in-reading] line 67 reaches the raises at line 26 of refuses \
                 inside a reading, and a raises or a warns sits in the test's body"
                    .to_owned()
            ),
        ],
        "a raises by its type alone, a warns with match= and a raises that fails each give \
         the line of the test and of the helper; inside a reading the check is another"
    );
}

#[test]
fn a_helper_refuses_no_other_manager_and_no_piece_of_a_fixture_of_a_cleanup_or_of_a_thread() {
    with_the_kit();
    let test_helper = module("test_helper_pieces.py", HELPER_PIECES);
    let old = |reaches| {
        Err(format!(
            "[piece-in-helper] {}",
            in_a_helper(reaches, "warns", 16, "expect_old")
        ))
    };

    assert_eq!(
        results(
            &test_helper,
            &["test_calm", "test_fixture", "test_cleanup", "test_thread"],
        ),
        [old(72), old(78), old(85), old(96)],
        "a helper's manager that is no piece, a piece that a fixture's build enters, one that \
         the cleanup of a with enters and one that a thread enters are each let through, so \
         the line names the piece that the act enters after it"
    );
}

#[test]
fn a_suppressed_piece_in_a_helper_gives_the_outcome_without_the_check() {
    with_the_kit();
    let test_helper = module("test_helper_pieces.py", HELPER_PIECES);
    let reason = "the helper checks the raise";

    let runs = suppressed_runs(
        &test_helper,
        &["test_raises", "test_missed", "test_alone"],
        &[("piece-in-helper", reason)],
    );

    assert_eq!(
        runs,
        [
            (
                Ok(Kind::Passed),
                warned(
                    "piece-in-helper",
                    &in_a_helper(52, "raises", 11, "expect_closed"),
                    reason
                )
            ),
            (
                Ok(Kind::Raised {
                    exception: "AssertionError: the raises at line 21 expects KeyError \
                                matching 'k', and the statement did not raise it"
                        .to_owned(),
                    whence: Some(
                        "raised in expect_missed() at test_helper_pieces.py:21".to_owned()
                    ),
                }),
                warned(
                    "piece-in-helper",
                    &in_a_helper(62, "raises", 21, "expect_missed"),
                    reason
                )
            ),
            (
                Ok(Kind::Passed),
                warned(
                    "piece-in-helper",
                    &in_a_helper(112, "warns", 16, "expect_old"),
                    reason
                )
            ),
        ],
        "the case passes with a warning, a piece in the helper that fails still gives raised, \
         and a piece that only a reading alone enters ends no reading"
    );
}

#[test]
fn a_known_failure_takes_a_piece_that_fails_and_keeps_a_raise_of_another_type() {
    with_the_kit();
    let test_pieces = module("test_pieces.py", PIECES);
    let marks = Marks {
        known_failure: Some("the shelf is closed"),
        ..Marks::default()
    };

    let (load, ran) = under(
        &test_pieces,
        &["test_missed", "test_held", "test_other_type"],
        &marks,
    );
    load.expect("the module loads");
    let kinds: Vec<_> = ran
        .into_iter()
        .map(|(result, _)| result.map_err(|error| error.to_string()))
        .collect();

    assert_eq!(
        kinds,
        [
            Ok(Kind::KnownFailure {
                reason: "the shelf is closed".to_owned(),
            }),
            Ok(Kind::KnownFailurePassed),
            Ok(Kind::Raised {
                exception: "ValueError: invalid literal for int() with base 10: 'x'".to_owned(),
                whence: None,
            }),
        ],
        "a known failure takes the failure of a piece; a piece that holds makes it a known \
         failure that passed; a raise of another type stays raised"
    );
}

#[test]
fn a_suppressed_act_after_a_piece_gives_the_outcome_without_the_check() {
    with_the_kit();
    let test_pieces = module("test_pieces.py", PIECES);

    let runs = suppressed_runs(
        &test_pieces,
        &["test_after"],
        &[("act-after-piece", "the act reads the shelf")],
    );

    assert_eq!(
        runs,
        [(
            Ok(Kind::Passed),
            warned(
                "act-after-piece",
                &after_piece(41, 39),
                "the act reads the shelf"
            )
        )],
        "a suppression turns the line after the piece into a warning, and the case runs on"
    );
}

/// A module whose tests give warnings that no `warns` expects, in the act, in
/// a reading, and inside a `warns` that does not match them.
const WARNED: &str = r"import warnings

from purba import warns


def shout():
    warnings.warn('loud', UserWarning)
    return 1


def retire():
    warnings.warn('old', DeprecationWarning)
    return 1


def both():
    warnings.warn('old', DeprecationWarning)
    warnings.warn('loud', UserWarning)


def test_act():
    got = shout()
    assert got == 1


def test_deprecation():
    got = retire()
    assert got == 1


def test_reading():
    got = 1
    assert shout() == got


def test_later_reading():
    got = 1
    assert got == 1
    assert shout() == got


def test_two():
    shout()
    got = retire() + shout() + shout()
    assert got == 3


def test_sent_on():
    with warns(DeprecationWarning, match='^old$'):
        both()


def test_raised():
    shout()
    raise ValueError('no')


FLAG = True


def test_one_way():
    got = 1 if FLAG else 2
    shout()
    assert got == 1


def test_quiet():
    got = 1
    assert got == 1


def test_warned_above():
    shout()
    got = 1 if FLAG else 2
    assert got == 1


def test_between():
    shout()
    got = 1 if FLAG else 2
    retire()
    assert got == 1


def test_one_line():
    got = shout() + retire()
    assert got == 2


def test_shown_elsewhere():
    warnings.showwarning = lambda *shown: None
    got = shout()
    assert got == 1
";

/// The `UserWarning` of `shout`, which the line `line` of a test led to.
fn loud(line: usize) -> String {
    format!("line {line} gave UserWarning: loud (test_warned.py:7)")
}

/// The words of an unexpected warning: each of `warnings` in turn, then the
/// rule.
fn unexpected(warnings: &[String]) -> String {
    format!(
        "{}, and a test expects a warning by warns",
        warnings.join("; ")
    )
}

#[test]
fn a_warning_that_the_test_does_not_expect_is_a_project_error_of_its_case() {
    with_the_kit();
    let test_warned = module("test_warned.py", WARNED);
    let refused =
        |warnings: &[String]| Err(format!("[unexpected-warning] {}", unexpected(warnings)));
    let old = "line 44 gave DeprecationWarning: old (test_warned.py:12)".to_owned();

    assert_eq!(
        results(
            &test_warned,
            &[
                "test_act",
                "test_deprecation",
                "test_reading",
                "test_later_reading",
                "test_two",
                "test_sent_on",
                "test_quiet",
            ]
        ),
        [
            refused(&[loud(22)]),
            refused(&["line 27 gave DeprecationWarning: old (test_warned.py:12)".to_owned()]),
            refused(&[loud(33)]),
            refused(&[loud(39)]),
            refused(&[loud(43), old, loud(44)]),
            refused(&["line 49 gave UserWarning: loud (test_warned.py:18)".to_owned()]),
            Ok(Kind::Passed),
        ],
        "a warning in the act or in a reading names the test's line and the place that warned; \
         a DeprecationWarning counts; a reading that a fork reads alone gives it once; each \
         distinct warning shows once, in turn; a warns sends on what it does not match, from \
         the line of its with; a case that warns nothing passes"
    );
}

#[test]
fn a_raise_that_ends_the_call_ranks_above_an_unexpected_warning_and_a_path_fault_joins_it() {
    with_the_kit();
    let test_warned = module("test_warned.py", WARNED);

    assert_eq!(
        results(&test_warned, &["test_raised", "test_one_way"]),
        [
            Ok(Kind::Raised {
                exception: "ValueError: no".to_owned(),
                whence: None,
            }),
            Err(format!(
                "[second-path] line 62 went one way only, and the lines before the first \
                 expectation take one path; [unexpected-warning] {}",
                unexpected(&[loud(63)])
            )),
        ],
        "a raise outranks the warning before it; a fault of the paths and the warning join \
         in the order of their lines"
    );
}

#[test]
fn the_warnings_of_a_case_join_in_turn_as_one_clause_at_the_line_of_the_first() {
    with_the_kit();
    let test_warned = module("test_warned.py", WARNED);
    let one_way = |line: usize| {
        format!(
            "[second-path] line {line} went one way only, and the lines before the first \
             expectation take one path"
        )
    };
    let old = |line: usize| format!("line {line} gave DeprecationWarning: old (test_warned.py:12)");

    assert_eq!(
        results(
            &test_warned,
            &["test_warned_above", "test_between", "test_one_line"]
        ),
        [
            Err(format!(
                "[unexpected-warning] {}; {}",
                unexpected(&[loud(73)]),
                one_way(74)
            )),
            Err(format!(
                "[unexpected-warning] {}; {}",
                unexpected(&[loud(79), old(81)]),
                one_way(80)
            )),
            Err(format!(
                "[unexpected-warning] {}",
                unexpected(&[loud(86), old(86)])
            )),
        ],
        "a warning above a fault of the paths comes first; the warnings around a fault of the \
         paths join as one clause at the line of the first; two warnings of one line keep their \
         turn"
    );
}

#[test]
fn a_warning_that_a_replaced_showwarning_takes_does_not_count() {
    with_the_kit();
    let test_warned = module("test_warned.py", WARNED);

    assert_eq!(
        results(&test_warned, &["test_shown_elsewhere"]),
        [Ok(Kind::Passed)],
        "CPython hands the warning to the test's showwarning, and shows nothing"
    );
}

/// What each of `out` gave: its outcome or its error, whether the order judged
/// its suppressions, and each warning that they gave.
fn verdicts(out: Vec<Ran>) -> Vec<(Result<Kind, String>, bool, Warned)> {
    out.into_iter()
        .map(|(result, suppressed)| {
            let warned: Warned = suppressed
                .warnings
                .iter()
                .map(|warning| {
                    (
                        warning.check.clone(),
                        warning.words.clone(),
                        warning.reason.clone(),
                    )
                })
                .collect();
            (
                result.map_err(|error| error.to_string()),
                suppressed.judged,
                warned,
            )
        })
        .collect()
}

#[test]
fn a_suppressed_unexpected_warning_gives_the_outcome_and_a_case_that_raised_leaves_it_unjudged() {
    with_the_kit();
    let test_warned = module("test_warned.py", WARNED);

    let (load, out) = through(
        &test_warned,
        &["test_act", "test_raised", "test_quiet"],
        &[("unexpected-warning", "the shop shouts")],
    );
    load.expect("the module loads");

    assert_eq!(
        verdicts(out),
        [
            (
                Ok(Kind::Passed),
                true,
                warned(
                    "unexpected-warning",
                    &unexpected(&[loud(22)]),
                    "the shop shouts"
                )
            ),
            (
                Ok(Kind::Raised {
                    exception: "ValueError: no".to_owned(),
                    whence: None,
                }),
                false,
                Vec::new()
            ),
            (Ok(Kind::Passed), true, Vec::new()),
        ],
        "a suppression turns the warning into a suppressed verdict, and the case passes; a \
         case that raised leaves the suppression unjudged; a quiet case judges it, and it \
         gives nothing"
    );
}

#[test]
fn a_module_that_warns_as_it_loads_is_a_project_error_of_the_module() {
    let loads = module(
        "test_load_warned.py",
        "import warnings\n\nwarnings.warn('old', DeprecationWarning)\n\n\n\
         def test_one():\n    got = 1\n    assert got == 1\n",
    );

    let (load, ran) = through(&loads, &["test_one"], &[]);

    assert_eq!(
        (load, ran.len()),
        (
            Err(
                "project error: [unexpected-warning] importing the file gave \
                 DeprecationWarning: old (test_load_warned.py:3)"
                    .to_owned()
            ),
            0
        ),
        "the warning stops the module, and no test runs; CPython's own filters hide a \
         DeprecationWarning, so the load runs under the filter always"
    );
}

/// A module that warns as it loads, and whose second test warns in its act.
const LOADS_WARNED: &str = "import warnings

warnings.warn('old', DeprecationWarning)


def shout():
    warnings.warn('loud', UserWarning)
    return 1


def test_quiet():
    got = 1
    assert got == 1


def test_loud():
    got = shout()
    assert got == 1
";

#[test]
fn a_suppression_of_the_module_lets_the_load_warn_and_each_case_shows_its_warnings() {
    let loads = module("test_loads_warned.py", LOADS_WARNED).suppressing_load_warnings();
    let reason = "the module loads a library that warns";
    let loaded = "importing the file gave DeprecationWarning: old (test_loads_warned.py:3)";

    let (load, out) = through(
        &loads,
        &["test_quiet", "test_loud"],
        &[("unexpected-warning", reason)],
    );
    load.expect("the module loads");

    assert_eq!(
        verdicts(out),
        [
            (
                Ok(Kind::Passed),
                true,
                warned("unexpected-warning", loaded, reason)
            ),
            (
                Ok(Kind::Passed),
                true,
                warned(
                    "unexpected-warning",
                    &format!(
                        "{loaded}; {}",
                        unexpected(&[
                            "line 17 gave UserWarning: loud (test_loads_warned.py:7)".to_owned()
                        ])
                    ),
                    reason
                )
            ),
        ],
        "each case shows the warnings of the load, which name no rule, and a case that warns \
         joins its own after them"
    );
}

/// A module whose tests warn as a fixture builds, in the undo of a stock, in a
/// thread of the act, and in a reading alone.
const STAGED: &str = r"import os
import threading
import warnings

from purba import Checkpoints, Fingerprints, use


def made():
    warnings.warn('made', UserWarning)
    return 1


def shout():
    warnings.warn('loud', UserWarning)
    return 1


class Drawer(Checkpoints[int, int], Fingerprints[int]):
    def open(self):
        return 0

    def checkpoint(self, value, /):
        return 0

    def restore(self, value, mark, /):
        warnings.warn('put back', UserWarning)

    def fingerprint(self, value, /):
        return value


SEEN = []


def note():
    SEEN.append(1)
    return 1


def check():
    if not SEEN:
        warnings.warn('alone', UserWarning)
    return 1


def test_built(n=use(made)):
    got = n
    assert got == 1


def test_undone(n=use(Drawer)):
    got = n
    assert got == 0


def test_built_and_act(n=use(made)):
    got = n + shout()
    assert got == 2


def test_act_and_undone(n=use(Drawer)):
    got = n + shout()
    assert got == 1


def test_thread():
    thread = threading.Thread(target=shout)
    thread.start()
    thread.join()
    got = 1
    assert got == 1


def test_read_alone():
    assert note() == 1
    assert check() == 1


def test_replayed():
    r, w = os.pipe()
    assert note() == 1
    assert check() == 1
";

#[test]
fn a_warning_counts_in_each_stage_of_the_case_and_a_reading_alone_adds_none() {
    with_the_kit();
    let staged = module("test_staged.py", STAGED);
    let refused = |warnings: &[&str]| {
        let warnings: Vec<String> = warnings.iter().map(|&words| words.to_owned()).collect();
        Err(format!("[unexpected-warning] {}", unexpected(&warnings)))
    };
    let made = "the build of its inputs gave UserWarning: made (test_staged.py:9)";
    let put_back = "the undo of its stocks gave UserWarning: put back (test_staged.py:26)";

    assert_eq!(
        results(
            &staged,
            &[
                "test_built",
                "test_undone",
                "test_built_and_act",
                "test_act_and_undone",
                "test_thread",
                "test_read_alone",
                "test_replayed",
            ]
        ),
        [
            refused(&[made]),
            refused(&[put_back]),
            refused(&[made, "line 57 gave UserWarning: loud (test_staged.py:14)"]),
            refused(&[
                "line 62 gave UserWarning: loud (test_staged.py:14)",
                put_back
            ]),
            refused(&["the call of the test gave UserWarning: loud (test_staged.py:14)"]),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
        ],
        "the build comes before the act, and the undo after it; a warning that no line of the \
         test leads to is the call's; a fork or a replay that reads an expectation alone warns, \
         and adds nothing"
    );
}

/// A module whose tests warn a `SyntaxWarning` as a fixture builds, in the undo
/// of a stock, in a thread of the act, and by hand in a line of the test.
const COMPILED: &str = r#"import threading
import warnings

from purba import Checkpoints, Fingerprints, use


def made():
    return len(eval(compile('"\\d"', 'made.py', 'eval')))


def compiles():
    compile('"\\d"', 'threaded.py', 'eval')


class Drawer(Checkpoints[int, int], Fingerprints[int]):
    def open(self):
        return 0

    def checkpoint(self, value, /):
        return 0

    def restore(self, value, mark, /):
        compile('"\\d"', 'undone.py', 'eval')

    def fingerprint(self, value, /):
        return value


def test_built(n=use(made)):
    got = n
    assert got == 2


def test_undone(n=use(Drawer)):
    got = n
    assert got == 0


def test_thread():
    thread = threading.Thread(target=compiles)
    thread.start()
    thread.join()
    got = 1
    assert got == 1


def test_by_hand():
    warnings.warn('by hand', SyntaxWarning)
    got = 1
    assert got == 1
"#;

#[test]
fn a_syntax_warning_counts_in_no_stage_of_the_case() {
    with_the_kit();
    let compiled = module("test_compiled.py", COMPILED);

    assert_eq!(
        results(
            &compiled,
            &["test_built", "test_undone", "test_thread", "test_by_hand"]
        ),
        [
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
            Ok(Kind::Passed),
        ],
        "a SyntaxWarning counts in no stage: not as a fixture builds, in the undo, or in a \
         thread of the act, and not when a line of the test warns one by hand"
    );
}
