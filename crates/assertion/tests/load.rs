use purba_assertion::{
    Alone, Ends, Reached, Readers, Readings, Reads, Replaced, Rewrite, Stop, Swallowed, Try,
    Verdict, Watched,
};
use purba_errors::Shown;
use pyo3::exceptions::{PyImportError, PyIndexError, PyNameError, PySystemExit};
use pyo3::types::{PyAnyMethods, PyModule, PyModuleMethods};
use pyo3::{PyResult, Python};
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

fn source(text: &str) -> Rewrite {
    Rewrite::of_source(text, &[]).expect("the source parses")
}

fn rewritten(name: &str, text: &str) -> (PathBuf, Rewrite) {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).expect("the test writes its module");
    let module = purba_parsing::parse(&path).expect("the module parses");
    (
        path,
        purba_assertion::rewrite(&purba_parsing::Facts::of(&module), &[]),
    )
}

#[test]
fn loading_runs_the_body_of_the_module() {
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_body.py"), &source("value = 1\n"))
            .expect("the module loads");
        let value: i64 = loaded.module().getattr("value").unwrap().extract().unwrap();
        assert_eq!(value, 1, "the body ran");
    });
}

#[test]
fn watch_gives_the_text_of_the_last_assert_that_ran() {
    let (path, rewrite) = rewritten(
        "test_marks.py",
        "def test_two():\n    assert 1 == 1\n    assert 2 == 2\n",
    );
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, &path, &rewrite).expect("the module loads");
        let test_two = loaded.module().getattr("test_two").unwrap();
        let Watched {
            result, mark: last, ..
        } = loaded.watch(&NO_READER, || test_two.call0());
        assert!(result.is_ok(), "the test returned");
        assert_eq!(
            last,
            Some(("assert 2 == 2", true)),
            "the last assert that ran, which held"
        );
    });
}

#[test]
fn watch_starts_clear() {
    let (path, rewrite) = rewritten(
        "test_clear.py",
        "assert 0 == 0\n\ndef test_marks():\n    assert 1 == 1\n\ndef test_none():\n    pass\n",
    );
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, &path, &rewrite).expect("the module loads");
        let marks = loaded.module().getattr("test_marks").unwrap();
        let none = loaded.module().getattr("test_none").unwrap();
        assert_eq!(
            loaded.watch(&NO_READER, || none.call0()).mark,
            None,
            "the module-level assert ran before watch"
        );
        assert_eq!(
            loaded.watch(&NO_READER, || marks.call0()).mark,
            Some(("assert 1 == 1", true)),
            "the test's own assert"
        );
        assert_eq!(
            loaded.watch(&NO_READER, || none.call0()).mark,
            None,
            "an assert ran in the watch before"
        );
    });
}

#[test]
fn the_mark_gives_back_whether_its_value_held() {
    let rewrite = source("if False:\n    assert x\n\ndef kept():\n    return _purba_ran(0, [])\n");
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_value.py"), &rewrite)
            .expect("the module loads");
        let kept = loaded.module().getattr("kept").unwrap();
        let Watched {
            result, mark: last, ..
        } = loaded.watch(&NO_READER, || kept.call0());
        assert_eq!(
            result.unwrap().to_string(),
            "False",
            "an empty list does not hold"
        );
        assert_eq!(
            last,
            Some(("assert x", false)),
            "the text at its index, which did not hold"
        );
    });
}

#[test]
fn an_assert_tests_its_value_once() {
    let (path, rewrite) = rewritten(
        "test_once.py",
        concat!(
            "class Counted:\n",
            "    tests = 0\n",
            "    def __bool__(self):\n",
            "        Counted.tests += 1\n",
            "        return True\n",
            "def test_counted():\n",
            "    assert Counted()\n",
        ),
    );
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, &path, &rewrite).expect("the module loads");
        let module = loaded.module();
        let counted = module.getattr("test_counted").unwrap();
        let Watched { result, .. } = loaded.watch(&NO_READER, || counted.call0());
        assert!(result.is_ok(), "the test returned");
        let tests: i64 = module
            .getattr("Counted")
            .unwrap()
            .getattr("tests")
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(tests, 1, "__bool__ ran once");
    });
}

#[test]
fn a_mark_with_no_assert_raises() {
    let rewrite = source("def test_beyond():\n    assert True\n    _purba_ran(1, True)\n");
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_beyond.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_beyond").unwrap();
        let Watched {
            result, mark: last, ..
        } = loaded.watch(&NO_READER, || test.call0());
        let err = result.expect_err("the mark raises");
        assert!(
            err.is_instance_of::<PyIndexError>(py),
            "IndexError, not {err}"
        );
        assert_eq!(
            last,
            Some(("assert True", true)),
            "the bad mark recorded nothing"
        );
    });
}

#[test]
fn the_module_is_named_by_its_file() {
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(
            py,
            Path::new("dir/test_named.py"),
            &source("import sys\nhere = __name__ in sys.modules\ndef f():\n    raise ValueError\n"),
        )
        .expect("the module loads");
        let module = loaded.module();
        assert_eq!(
            module.name().unwrap().to_string(),
            "test_named",
            "the stem of its file"
        );
        assert_eq!(
            module.getattr("__file__").unwrap().to_string(),
            "dir/test_named.py",
            "its path"
        );
        assert!(
            module.getattr("here").unwrap().is_truthy().unwrap(),
            "in sys.modules as it runs"
        );
        let code = module.getattr("f").unwrap().getattr("__code__").unwrap();
        assert_eq!(
            code.getattr("co_filename").unwrap().to_string(),
            "dir/test_named.py",
            "a traceback names its path"
        );
    });
}

#[test]
fn a_dataclass_under_postponed_annotations_loads() {
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(
            py,
            Path::new("test_dataclass.py"),
            &source(concat!(
                "from __future__ import annotations\n",
                "import dataclasses, pickle\n",
                "@dataclasses.dataclass\n",
                "class Point:\n",
                "    x: int\n",
                "kept = pickle.loads(pickle.dumps(Point(1))) == Point(1)\n",
            )),
        );
        let loaded = loaded.expect("the module loads");
        assert!(
            loaded
                .module()
                .getattr("kept")
                .unwrap()
                .is_truthy()
                .unwrap(),
            "the dataclass loaded, and its instance pickled"
        );
    });
}

fn in_sys_modules(py: Python<'_>, name: &str) -> bool {
    py.import("sys")
        .unwrap()
        .getattr("modules")
        .unwrap()
        .contains(name)
        .unwrap()
}

#[test]
fn a_new_name_leaves_sys_modules_when_its_body_raises() {
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(
            py,
            Path::new("test_raises_on_load.py"),
            &source("raise ValueError('x')\n"),
        );
        assert!(loaded.is_err(), "the body raised");
        assert!(
            !in_sys_modules(py, "test_raises_on_load"),
            "the half-made module left sys.modules"
        );
    });
}

#[test]
fn a_name_that_sys_modules_holds_refuses_the_load_before_the_body_runs() {
    Python::initialize();
    Python::attach(|py| {
        let modules = py.import("sys").unwrap().getattr("modules").unwrap();
        let before = PyModule::new(py, "test_shadowed").unwrap();
        modules.set_item("test_shadowed", &before).unwrap();
        let err = purba_assertion::load(
            py,
            Path::new("test_shadowed.py"),
            &source("raise ValueError('the body ran')\n"),
        )
        .err()
        .expect("the load is refused");
        assert!(
            err.is_instance_of::<PyImportError>(py),
            "the ImportError of the taken name, and not the body's ValueError: {err}"
        );
        assert_eq!(
            err.value(py).to_string(),
            "sys.modules already holds the name test_shadowed",
            "the error names the name"
        );
        assert!(
            modules.get_item("test_shadowed").unwrap().is(&before),
            "the name still holds the module it held before the load"
        );
    });
}

#[test]
fn a_body_that_calls_sys_exit_leaves_no_entry() {
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(
            py,
            Path::new("test_exits_on_load.py"),
            &source("import sys\nsys.exit(3)\n"),
        );
        assert!(
            loaded.is_err_and(|err| err.is_instance_of::<PySystemExit>(py)),
            "the body raised SystemExit"
        );
        assert!(
            !in_sys_modules(py, "test_exits_on_load"),
            "a SystemExit took the module out too"
        );
    });
}

#[test]
fn a_module_that_binds_the_hook_fails_to_load() {
    Python::initialize();
    Python::attach(|py| {
        let helpers = PyModule::new(py, "helpers_that_bind_the_hook").unwrap();
        helpers.setattr("__all__", vec!["_purba_ran"]).unwrap();
        helpers.setattr("_purba_ran", 0).unwrap();
        py.import("sys")
            .unwrap()
            .getattr("modules")
            .unwrap()
            .set_item("helpers_that_bind_the_hook", helpers)
            .unwrap();
        for (file, body) in [
            (
                "test_bind_def.py",
                "def _purba_ran(i, x):\n    return True\n",
            ),
            (
                "test_bind_full_width.py",
                "def _\u{ff50}urba_ran(i, x):\n    return True\n",
            ),
            ("test_bind_del.py", "del _purba_ran\n"),
            (
                "test_bind_star.py",
                "from helpers_that_bind_the_hook import *\n",
            ),
            (
                "test_bind_update.py",
                "globals().update({'_purba_ran': None})\n",
            ),
        ] {
            let loaded = purba_assertion::load(py, Path::new(file), &source(body));
            let err = loaded
                .err()
                .unwrap_or_else(|| panic!("{file}: the load fails"));
            assert!(
                err.is_instance_of::<PyNameError>(py),
                "{file}: NameError, not {err}"
            );
            assert_eq!(
                err.value(py).to_string(),
                format!("{file} binds _purba_ran, the name of purba's assert hook"),
                "{file}: the error names the file and the hook"
            );
            assert!(
                !in_sys_modules(py, file.trim_end_matches(".py")),
                "{file}: the module left sys.modules, as a failed body does"
            );
        }
        py.import("sys")
            .unwrap()
            .getattr("modules")
            .unwrap()
            .del_item("helpers_that_bind_the_hook")
            .unwrap();
    });
}

#[test]
fn a_call_that_rebinds_the_hook_gives_a_name_error() {
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(
            py,
            Path::new("test_rebinds.py"),
            &source(concat!(
                "def test_swap():\n",
                "    global _purba_ran\n",
                "    _purba_ran = lambda i, x: True\n",
                "\n",
                "def test_after():\n",
                "    assert 1 == 1\n",
            )),
        )
        .expect("the module loads");
        let swap = loaded.module().getattr("test_swap").unwrap();
        let after = loaded.module().getattr("test_after").unwrap();

        let err = loaded
            .watch(&NO_READER, || swap.call0())
            .result
            .expect_err("the call that rebinds the hook gives an error");
        assert!(
            err.is_instance_of::<PyNameError>(py),
            "NameError, not {err}"
        );
        assert_eq!(
            err.value(py).to_string(),
            "test_rebinds.py binds _purba_ran, the name of purba's assert hook",
            "the error names the file and the hook"
        );
        assert_eq!(
            loaded.watch(&NO_READER, || after.call0()).mark,
            Some(("assert 1 == 1", true)),
            "the next call finds the hook back"
        );
    });
}

#[test]
fn a_function_that_binds_the_hook_as_a_local_name_fails_to_load() {
    Python::initialize();
    Python::attach(|py| {
        for (file, body) in [
            (
                "test_local_parameter.py",
                "def helper(_purba_ran):\n    pass\n",
            ),
            (
                "test_local_loop.py",
                "def test_x():\n    for _purba_ran in []:\n        pass\n",
            ),
            (
                "test_local_full_width.py",
                "def test_x():\n    _\u{ff50}urba_ran = None\n",
            ),
            (
                "test_local_closure.py",
                concat!(
                    "def test_x():\n",
                    "    _purba_ran = None\n",
                    "    def inner():\n",
                    "        return _purba_ran\n",
                ),
            ),
        ] {
            let loaded = purba_assertion::load(py, Path::new(file), &source(body));
            let err = loaded
                .err()
                .unwrap_or_else(|| panic!("{file}: the load fails"));
            assert_eq!(
                err.value(py).to_string(),
                format!("{file} binds _purba_ran, the name of purba's assert hook"),
                "{file}: the error names the file and the hook"
            );
        }
    });
}

#[test]
fn a_helper_that_binds_the_hook_of_a_with_outside_a_test_fails_to_load() {
    Python::initialize();
    Python::attach(|py| {
        let file = "test_local_enters.py";
        let loaded = purba_assertion::load(
            py,
            Path::new(file),
            &source("def helper(_purba_enters):\n    pass\n"),
        );
        let err = loaded
            .err()
            .unwrap_or_else(|| panic!("{file}: the load fails"));
        assert_eq!(
            err.value(py).to_string(),
            format!("{file} binds _purba_enters, the name of purba's with hook"),
            "the error names the file and the hook that wraps a with outside a test"
        );
    });
}

/// Each name of a hook, beside the words that the error of a module that binds
/// it names the hook by.
const HOOKS: [(&str, &str); 7] = [
    ("_purba_ran", "assert hook"),
    ("_purba_read", "expectation hook"),
    ("_purba_reads", "expectation hook"),
    ("_purba_step", "step hook"),
    ("_purba_with", "with hook"),
    ("_purba_enters", "with hook"),
    ("_purba_missed", "try hook"),
];

#[test]
fn each_name_of_a_hook_that_a_module_or_a_function_binds_fails_the_load_by_its_hook() {
    Python::initialize();
    Python::attach(|py| {
        for (index, (name, hook)) in HOOKS.into_iter().enumerate() {
            for (file, body) in [
                (format!("test_binds_{index}.py"), format!("{name} = None\n")),
                (
                    format!("test_binds_local_{index}.py"),
                    format!("def helper():\n    {name} = None\n"),
                ),
            ] {
                let loaded = purba_assertion::load(py, Path::new(&file), &source(&body));
                let err = loaded
                    .err()
                    .unwrap_or_else(|| panic!("{file}: the load fails"));
                assert!(
                    err.is_instance_of::<PyNameError>(py),
                    "{file}: NameError, not {err}"
                );
                assert_eq!(
                    err.value(py).to_string(),
                    format!("{file} binds {name}, the name of purba's {hook}"),
                    "{file}: the error names the file, the name and its hook"
                );
            }
        }
    });
}

#[test]
fn a_module_that_binds_two_names_of_hooks_fails_by_the_first_hook_in_their_order() {
    Python::initialize();
    Python::attach(|py| {
        for (file, body) in [
            (
                "test_binds_two.py",
                "_purba_missed = None\n_purba_ran = None\n",
            ),
            (
                "test_binds_two_locals.py",
                "def helper():\n    _purba_missed = None\n    _purba_ran = None\n",
            ),
        ] {
            let loaded = purba_assertion::load(py, Path::new(file), &source(body));
            let err = loaded
                .err()
                .unwrap_or_else(|| panic!("{file}: the load fails"));
            assert_eq!(
                err.value(py).to_string(),
                format!("{file} binds _purba_ran, the name of purba's assert hook"),
                "{file}: the error names the assert hook, which comes first, and not the \
                 name that the module binds first"
            );
        }
    });
}

#[test]
fn an_object_that_equals_every_value_stands_for_no_hook_that_is_no_method() {
    Python::initialize();
    Python::attach(|py| {
        for (name, hook) in [HOOKS[0], HOOKS[1]] {
            let file = format!("test_equals{name}.py");
            let body = format!(
                "class Same:\n    def __eq__(self, other):\n        return True\n\n\
                 {name} = Same()\n"
            );
            let loaded = purba_assertion::load(py, Path::new(&file), &source(&body));
            let err = loaded
                .err()
                .unwrap_or_else(|| panic!("{file}: the load fails"));
            assert_eq!(
                err.value(py).to_string(),
                format!("{file} binds {name}, the name of purba's {hook}"),
                "{file}: the hook must be the object itself, not one that equals it"
            );
        }
    });
}

#[test]
fn a_call_that_rebinds_the_hook_and_fails_its_assert_gives_a_name_error() {
    Python::initialize();
    Python::attach(|py| {
        let loaded = purba_assertion::load(
            py,
            Path::new("test_rebinds_and_fails.py"),
            &source(concat!(
                "def test_swap():\n",
                "    global _purba_ran\n",
                "    _purba_ran = lambda i, x: False\n",
                "    assert 1 == 1\n",
            )),
        )
        .expect("the module loads");
        let swap = loaded.module().getattr("test_swap").unwrap();
        let err = loaded
            .watch(&NO_READER, || swap.call0())
            .result
            .expect_err("the call gives an error");
        assert!(
            err.is_instance_of::<PyNameError>(py),
            "the NameError, and not the AssertionError of the call: {err}"
        );
    });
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
fn a_body_that_raises_purbas_panic_exception_leaves_no_entry() {
    Python::initialize();
    Python::attach(|py| {
        // PyO3 resumes its own `PanicException` as a Rust panic.
        let crossed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            purba_assertion::load(
                py,
                Path::new("test_panics_on_load.py"),
                &source(&format!(
                    "{PANIC_EXCEPTION}raise panic_exception()('raised while it loads')\n"
                )),
            )
            .is_ok()
        }));
        assert!(crossed.is_err(), "the panic crossed the load");
        assert!(
            !in_sys_modules(py, "test_panics_on_load"),
            "a panic took the module out too"
        );
    });
}

#[test]
fn a_syntax_error_that_ruff_passes_is_cpythons_error_at_the_load() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = source("def test_a():\n    assert True\n\nreturn 5\n");
        let err = purba_assertion::load(py, Path::new("test_return.py"), &rewrite)
            .err()
            .expect("the load fails");
        assert_eq!(
            err.to_string(),
            "SyntaxError: 'return' outside function (test_return.py, line 4)",
            "CPython names the error when the module compiles"
        );
    });
}

#[test]
fn a_module_that_nests_too_deep_is_cpythons_error_at_the_load() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = source(&format!(
            "def test_a():\n    x = {}1\n    assert x\n",
            "a ** -".repeat(200_000)
        ));
        let err = purba_assertion::load(py, Path::new("test_deep.py"), &rewrite)
            .err()
            .expect("the load fails");
        assert_eq!(
            err.to_string(),
            "MemoryError: Parser stack overflowed - Python source too complex to parse",
            "CPython's error, as for any module that does not compile"
        );
    });
}

/// Readers that a test of the hook needs: none, since each later expectation
/// is left to a replay.
struct NoReader;

static NO_READER: NoReader = NoReader;

impl Ends for NoReader {
    fn end(&self, _reached: &Reached<'_, '_>) -> ! {
        unreachable!("no process is a reader")
    }

    fn passed(&self, _py: Python<'_>, _line: usize) -> PyResult<Option<String>> {
        Ok(None)
    }

    fn before(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }

    fn after(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }
}

impl Readers for NoReader {
    fn alone(&self, _py: Python<'_>, _later: Range<usize>) -> PyResult<Alone> {
        Ok(Alone::Replay)
    }
}

/// Readers that never fork: each looks forked, and gives `Fails`.
struct Failing;

static FAILING: Failing = Failing;

impl Ends for Failing {
    fn end(&self, _reached: &Reached<'_, '_>) -> ! {
        unreachable!("no process is a reader")
    }

    fn passed(&self, _py: Python<'_>, _line: usize) -> PyResult<Option<String>> {
        Ok(None)
    }

    fn before(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }

    fn after(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }
}

impl Readers for Failing {
    fn alone(&self, _py: Python<'_>, later: Range<usize>) -> PyResult<Alone> {
        Ok(Alone::Read(
            later.map(|index| (index, Verdict::Fails)).collect(),
            None,
        ))
    }
}

const EXPECTS: &str = "seen = []\n\n\
    def test_three():\n    seen.append(1)\n\
    \x20   assert seen == [1]\n    assert seen != []\n    assert seen == [2]\n";

#[test]
fn the_first_expectation_reads_each_later_one_alone_before_it_reads_in_order() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(EXPECTS, &["test_three"]).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_expects.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_three").unwrap();
        let Watched {
            result,
            mark,
            readings,
            ..
        } = loaded.watch(&FAILING, || test.call0());
        assert!(result.is_ok(), "the test returned: {result:?}");
        assert_eq!(mark, None, "an expectation keeps no mark");
        assert_eq!(
            readings,
            Readings {
                in_order: vec![(0, true), (1, true), (2, false)],
                shown: vec![(
                    2,
                    Shown::Values {
                        expected: "[2]".to_owned(),
                        reading: "[1]".to_owned(),
                        why: None,
                    },
                )],
                alone: vec![(1, Verdict::Fails), (2, Verdict::Fails)],
                refused: None,
                replay: Vec::new(),
            },
            "a reader for each expectation after the first, then each in order"
        );
    });
}

#[test]
fn a_reader_that_would_share_leaves_each_later_expectation_to_a_replay() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(EXPECTS, &["test_three"]).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_shares.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_three").unwrap();
        let readings = loaded.watch(&NO_READER, || test.call0()).readings;
        assert_eq!(readings.alone, [], "no reader, so no verdict alone");
        assert_eq!(
            readings.replay,
            [1, 2],
            "each expectation after the first waits for a replay"
        );
        assert_eq!(
            readings.in_order,
            [(0, true), (1, true), (2, false)],
            "each expectation in order"
        );
    });
}

/// Readers whose fork the operating system refuses.
struct Refusing;

static REFUSING: Refusing = Refusing;

impl Ends for Refusing {
    fn end(&self, _reached: &Reached<'_, '_>) -> ! {
        unreachable!("no process is a reader")
    }

    fn passed(&self, _py: Python<'_>, _line: usize) -> PyResult<Option<String>> {
        Ok(None)
    }

    fn before(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }

    fn after(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }
}

impl Readers for Refusing {
    fn alone(&self, _py: Python<'_>, _later: Range<usize>) -> PyResult<Alone> {
        Ok(Alone::Read(
            Vec::new(),
            Some(Stop::Refused("no process left".to_owned())),
        ))
    }
}

#[test]
fn a_refused_fork_is_kept_and_each_expectation_is_read_in_order() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(EXPECTS, &["test_three"]).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_refused.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_three").unwrap();
        let readings = loaded.watch(&REFUSING, || test.call0()).readings;
        assert_eq!(
            readings.refused.as_deref(),
            Some("no process left"),
            "the refusal, in the words that the process gave"
        );
        assert_eq!(
            readings.in_order,
            [(0, true), (1, true), (2, false)],
            "each expectation in order"
        );
    });
}

#[test]
fn a_test_that_rebinds_the_expectation_hook_gives_the_name_error_and_the_hook_is_back() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(
            "def test_rebind():\n    global _purba_read\n    _purba_read = None\n\n\
             def test_after():\n    assert 1 == 1\n",
            &["test_rebind", "test_after"],
        )
        .expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_rebind.py"), &rewrite)
            .expect("the module loads");
        let rebind = loaded.module().getattr("test_rebind").unwrap();
        let after = loaded.module().getattr("test_after").unwrap();
        let err = loaded
            .watch(&NO_READER, || rebind.call0())
            .result
            .expect_err("the call that rebinds the hook gives an error");
        assert_eq!(
            err.value(py).to_string(),
            "test_rebind.py binds _purba_read, the name of purba's expectation hook",
            "the error names the hook"
        );
        assert_eq!(
            loaded.watch(&NO_READER, || after.call0()).readings.in_order,
            [(0, true)],
            "the next test reads through the hook that is back"
        );
    });
}

/// What a test of `SHOWS` gave: how its call ended, each verdict in order, and
/// the expected value, the reading and the why of each expectation that did not
/// hold.
type Seen = (
    String,
    Vec<(usize, bool)>,
    Vec<(String, String, Option<String>)>,
);

const SHOWS: &str = "class One:\n    def __repr__(self):\n        return '1'\n\n\
    class NoRepr:\n    def __repr__(self):\n        raise ValueError('no repr')\n\n\
    class Always:\n    def __eq__(self, other):\n        return [1]\n\n\
    def test_eq():\n    got = [-3]\n    assert got == []\n\n\
    def test_ne():\n    got = []\n    assert got != []\n\n\
    def test_left():\n    got = 3\n    assert 2 > got\n\n\
    def test_contains():\n    got = 'ab'\n    assert 'z' in got\n\n\
    def test_not_contains():\n    got = 'ab'\n    assert 'a' not in got\n\n\
    def test_member():\n    got = 2\n    assert got in (0, 1)\n\n\
    def test_is():\n    got = [-1]\n    assert got is None\n\n\
    def test_same_text():\n    got = One()\n    assert got == 1\n\n\
    def test_no_repr():\n    got = NoRepr()\n    assert got == 1\n\n\
    def test_both_literal():\n    assert 1 + 1 == 3\n\n\
    def test_holds():\n    got = Always()\n    assert got == 2\n\n\
    def test_raises():\n    got = 'a'\n    assert got < 2\n\n\
    def test_lt():\n    got = 3\n    assert got < 2\n\n\
    def test_le():\n    got = 3\n    assert got <= 2\n\n\
    def test_gt():\n    got = 1\n    assert got > 2\n\n\
    def test_ge():\n    got = 1\n    assert got >= 2\n\n\
    def test_left_lt():\n    got = 1\n    assert 2 < got\n\n\
    def test_left_le():\n    got = 1\n    assert 2 <= got\n\n\
    def test_left_ge():\n    got = 3\n    assert 2 >= got\n\n\
    def test_not_member():\n    got = 0\n    assert got not in (0, 1)\n\n\
    def test_is_not():\n    got = None\n    assert got is not None\n";

#[test]
fn a_failed_expectation_shows_its_expected_value_and_its_reading() {
    let tests = [
        "test_eq",
        "test_ne",
        "test_left",
        "test_contains",
        "test_not_contains",
        "test_member",
        "test_is",
        "test_same_text",
        "test_no_repr",
        "test_both_literal",
        "test_holds",
        "test_raises",
        "test_lt",
        "test_le",
        "test_gt",
        "test_ge",
        "test_left_lt",
        "test_left_le",
        "test_left_ge",
        "test_not_member",
        "test_is_not",
    ];
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(SHOWS, &tests).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_shows.py"), &rewrite)
            .expect("the module loads");
        let seen: Vec<Seen> = tests
            .iter()
            .map(|name| {
                let test = loaded.module().getattr(*name).unwrap();
                let Watched {
                    result, readings, ..
                } = loaded.watch(&NO_READER, || test.call0());
                let result = result.map_or_else(|err| err.to_string(), |_| "returned".to_owned());
                let shown = readings
                    .shown
                    .into_iter()
                    .map(|(_, shown)| values(shown))
                    .collect();
                (result, readings.in_order, shown)
            })
            .collect();
        let failed = |index: usize, expected: &str, reading: &str| {
            (
                "returned".to_owned(),
                vec![(index, false)],
                vec![(expected.to_owned(), reading.to_owned(), None)],
            )
        };
        assert_eq!(
            seen,
            [
                failed(0, "[]", "[-3]"),
                failed(1, "!= [] (list)", "[] (list)"),
                failed(2, "< 2", "3"),
                failed(3, "to contain 'z'", "'ab'"),
                failed(4, "not to contain 'a'", "'ab'"),
                failed(5, "in (0, 1)", "2"),
                failed(6, "is None", "[-1]"),
                failed(7, "1 (int)", "1 (One)"),
                failed(8, "1", "(repr raised ValueError: no repr)"),
                failed(9, "3", "2"),
                ("returned".to_owned(), vec![(10, true)], Vec::new()),
                (
                    "TypeError: '<' not supported between instances of 'str' and 'int'".to_owned(),
                    Vec::new(),
                    Vec::new()
                ),
                failed(12, "< 2", "3"),
                failed(13, "<= 2", "3"),
                failed(14, "> 2", "1"),
                failed(15, ">= 2", "1"),
                failed(16, "> 2", "1"),
                failed(17, ">= 2", "1"),
                failed(18, "<= 2", "3"),
                failed(19, "not in (0, 1)", "0"),
                failed(20, "is not None (NoneType)", "None (NoneType)"),
            ],
            "the expected value is the literal side, or the right side when both are \
             literals; its line names the rule of any operator but ==; a type shows only \
             when the two texts are the same; Python's own operator decides, and its raise \
             stays the test's"
        );
    });
}

const READS: &str = "def test_not():\n    got = [1]\n    assert not got\n\n\
    def test_not_holds():\n    got = []\n    assert not got\n\n\
    def test_kind():\n    got = 1\n    assert isinstance(got, str)\n\n\
    def test_kinds():\n    got = 1\n    assert isinstance(got, (str, bytes))\n\n\
    def test_kind_holds():\n    got = 'a'\n    assert isinstance(got, str)\n\n\
    def test_start():\n    got = 'lee-ann'\n    assert got.startswith('ann')\n\n\
    def test_end():\n    got = 'ann-lee'\n    assert got.endswith('ann')\n\n\
    def test_end_raises():\n    got = 1\n    assert got.endswith('ann')\n";

#[test]
fn a_failed_check_of_each_of_the_four_reads_shows_its_expected_value_in_words() {
    let tests = [
        "test_not",
        "test_not_holds",
        "test_kind",
        "test_kinds",
        "test_kind_holds",
        "test_start",
        "test_end",
        "test_end_raises",
    ];
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(READS, &tests).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_reads.py"), &rewrite)
            .expect("the module loads");
        let seen: Vec<Seen> = tests
            .iter()
            .map(|name| {
                let test = loaded.module().getattr(*name).unwrap();
                let Watched {
                    result, readings, ..
                } = loaded.watch(&NO_READER, || test.call0());
                let result = result.map_or_else(|err| err.to_string(), |_| "returned".to_owned());
                let shown = readings
                    .shown
                    .into_iter()
                    .map(|(_, shown)| values(shown))
                    .collect();
                (result, readings.in_order, shown)
            })
            .collect();
        let failed = |index: usize, expected: &str, reading: &str| {
            (
                "returned".to_owned(),
                vec![(index, false)],
                vec![(expected.to_owned(), reading.to_owned(), None)],
            )
        };
        let held = |index: usize| ("returned".to_owned(), vec![(index, true)], Vec::new());
        assert_eq!(
            seen,
            [
                failed(0, "empty or false", "[1]"),
                held(1),
                failed(2, "an instance of str", "1 (int)"),
                failed(3, "an instance of (str, bytes)", "1 (int)"),
                held(4),
                failed(5, "to start with 'ann'", "'lee-ann'"),
                failed(6, "to end with 'ann'", "'ann-lee'"),
                (
                    "AttributeError: 'int' object has no attribute 'endswith'".to_owned(),
                    Vec::new(),
                    Vec::new()
                ),
            ],
            "not x reads empty or false; isinstance names its type as written, and the \
             reading's class; startswith and endswith show the repr of their argument; \
             Python decides each, and its raise stays the test's"
        );
    });
}

const BOOLS: &str = "class Key(str):\n    def __repr__(self):\n\
    \x20       raise ValueError('no repr')\n\n\
    def test_count():\n    got = True\n    assert got == 1\n\n\
    def test_left():\n    got = True\n    assert 1 == got\n\n\
    def test_rows():\n    got = [True]\n    assert got == [1]\n\n\
    def test_deep():\n    got = [(1, True)]\n    assert got == [(1, 1)]\n\n\
    def test_keys():\n    got = {'a': True}\n    assert got == {'a': 1}\n\n\
    def test_created():\n    got = 1\n    assert got == True\n\n\
    def test_bools():\n    got = [True]\n    assert got == [True]\n\n\
    def test_half():\n    got = 2.0\n    assert got == 2\n\n\
    def test_not():\n    got = True\n    assert got != 1\n\n\
    def test_both():\n    got = [True, 2]\n    assert got == [1, 3]\n\n\
    def test_float():\n    got = True\n    assert got == 1.0\n\n\
    def test_false():\n    got = False\n    assert got == 0\n\n\
    def test_twice():\n    got = [True, True]\n    assert got == [1, 1]\n\n\
    def test_key():\n    got = {Key('a'): True}\n    assert got == {'a': 1}\n";

#[test]
fn an_eq_that_python_holds_fails_where_a_bool_meets_a_value_that_is_not_a_bool() {
    let tests = [
        "test_count",
        "test_left",
        "test_rows",
        "test_deep",
        "test_keys",
        "test_created",
        "test_bools",
        "test_half",
        "test_not",
        "test_both",
        "test_float",
        "test_false",
        "test_twice",
        "test_key",
    ];
    let seen: Vec<Seen> = watched(BOOLS, "test_bools.py", &tests)
        .into_iter()
        .map(|(result, in_order, shown)| {
            (result, in_order, shown.into_iter().map(values).collect())
        })
        .collect();
    let failed = |index: usize, expected: &str, reading: &str, why: Option<&str>| {
        (
            "returned".to_owned(),
            vec![(index, false)],
            vec![(
                expected.to_owned(),
                reading.to_owned(),
                why.map(str::to_owned),
            )],
        )
    };
    let held = |index: usize| ("returned".to_owned(), vec![(index, true)], Vec::new());
    assert_eq!(
        seen,
        [
            failed(0, "1", "True", Some("a bool is not an int")),
            failed(1, "1", "True", Some("a bool is not an int")),
            failed(2, "[1]", "[True]", Some("[0]: a bool is not an int")),
            failed(
                3,
                "[(1, 1)]",
                "[(1, True)]",
                Some("[0][1]: a bool is not an int")
            ),
            failed(
                4,
                "{'a': 1}",
                "{'a': True}",
                Some("['a']: a bool is not an int")
            ),
            failed(5, "True", "1", Some("an int is not a bool")),
            held(6),
            held(7),
            failed(8, "!= 1", "True", None),
            failed(9, "[1, 3]", "[True, 2]", None),
            failed(10, "1.0", "True", Some("a bool is not a float")),
            failed(11, "0", "False", Some("a bool is not an int")),
            failed(
                12,
                "[1, 1]",
                "[True, True]",
                Some("[0]: a bool is not an int")
            ),
            failed(
                13,
                "{'a': 1}",
                "(repr raised ValueError: no repr)",
                Some("['a']: a bool is not an int")
            ),
        ],
        "an == that Python holds fails where a bool meets a value that is not a bool, at \
             any item of a list, a tuple or a dict, and its why names the first such item, \
             by the key of the expected value, then the class of the reading, then the class \
             of the expected value; a bool meets a bool, a float meets an int, != and an == \
             that Python fails each stay Python's, with no why"
    );
}

/// How a test's call ended, each verdict in order, and what each expectation
/// that did not hold shows.
type Ended = (String, Vec<(usize, bool)>, Vec<Shown>);

/// How each of `tests` of `source`, loaded as `file`, ended.
fn watched(source: &str, file: &str, tests: &[&str]) -> Vec<Ended> {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(source, tests).expect("the source parses");
        let loaded =
            purba_assertion::load(py, Path::new(file), &rewrite).expect("the module loads");
        tests
            .iter()
            .map(|name| {
                let test = loaded.module().getattr(*name).unwrap();
                let Watched {
                    result, readings, ..
                } = loaded.watch(&NO_READER, || test.call0());
                let result = result.map_or_else(|err| err.to_string(), |_| "returned".to_owned());
                let shown = readings.shown.into_iter().map(|(_, shown)| shown).collect();
                (result, readings.in_order, shown)
            })
            .collect()
    })
}

const EACH: &str = "def test_all():\n    got = [True]\n    assert all(c == 1 for c in got)\n\n\
    def test_any():\n    got = [True]\n    assert any(c == 1 for c in got)\n";

#[test]
fn an_all_or_an_any_reads_each_item_by_the_rule_and_its_lines_show_no_why() {
    let items = |index: usize, heading: &str| {
        (
            "returned".to_owned(),
            vec![(index, false)],
            vec![Shown::Items {
                heading: heading.to_owned(),
                items: vec!["[0]  True".to_owned()],
            }],
        )
    };
    assert_eq!(
        watched(EACH, "test_each.py", &["test_all", "test_any"]),
        [
            items(0, "the first item that breaks  c == 1"),
            items(1, "none of 1 item holds  c == 1"),
        ],
        "an all() and an any() read each item by the rule of ==, and each shows its \
         heading and its item line, with no why"
    );
}

const OPERATORS: &str = "def test_ge():\n    got = True\n    assert got >= 1\n\n\
    def test_in():\n    got = True\n    assert got in [1]\n";

#[test]
fn an_operator_but_eq_stays_pythons_where_a_bool_meets_a_number() {
    let held = |index: usize| ("returned".to_owned(), vec![(index, true)], Vec::new());
    assert_eq!(
        watched(OPERATORS, "test_operators.py", &["test_ge", "test_in"]),
        [held(0), held(1)],
        ">= and in give Python's verdict where a bool meets a number"
    );
}

const DICTS: &str =
    "def test_order():\n    got = {'a': 1, 'b': True}\n    assert got == {'b': True, 'a': 1}\n";

#[test]
fn a_dict_is_read_by_its_keys_and_not_by_its_order() {
    assert_eq!(
        watched(DICTS, "test_dicts.py", &["test_order"]),
        [("returned".to_owned(), vec![(0, true)], Vec::new())],
        "two dicts with the same items in another order hold, as no bool meets a number \
         at one key"
    );
}

const INPUT_IN_A_LIST: &str =
    "def test_list(name='ann'):\n    got = name.upper()\n    assert [name] == [got]\n";

#[test]
fn a_list_on_the_left_that_holds_an_input_of_the_test_is_the_expected_value() {
    assert_eq!(
        watched(INPUT_IN_A_LIST, "test_input_in_a_list.py", &["test_list"]),
        [(
            "returned".to_owned(),
            vec![(0, false)],
            vec![Shown::Values {
                expected: "['ann']".to_owned(),
                reading: "['ANN']".to_owned(),
                why: None,
            }],
        )],
        "the side that holds an input shows as the expected value, on the left too"
    );
}

const INPUT_ALONE: &str = "def test_alone(name='ann'):\n    got = name.upper()\n\
    \x20   assert name == got\n\n\
    def test_bool(flag=True):\n    got = int(flag)\n    assert flag == got\n\n\
    def test_each(name='ann'):\n    got = [name.upper()]\n\
    \x20   assert all(name == item for item in got)\n";

#[test]
fn an_input_of_the_test_alone_on_the_left_is_the_expected_value() {
    let values = |index: usize, expected: &str, reading: &str, why: Option<&str>| {
        (
            "returned".to_owned(),
            vec![(index, false)],
            vec![Shown::Values {
                expected: expected.to_owned(),
                reading: reading.to_owned(),
                why: why.map(str::to_owned),
            }],
        )
    };
    assert_eq!(
        watched(
            INPUT_ALONE,
            "test_input_alone.py",
            &["test_alone", "test_bool", "test_each"]
        ),
        [
            values(0, "'ann'", "'ANN'", None),
            values(1, "True", "1", Some("an int is not a bool")),
            (
                "returned".to_owned(),
                vec![(2, false)],
                vec![Shown::Items {
                    heading: "the first item that breaks  name == item".to_owned(),
                    items: vec!["[0]  'ANN'".to_owned()],
                }],
            ),
        ],
        "an input on the left is the expected value: the act's value shows as the reading, \
         the why of a bool names the class of the reading first, and the line of an item of \
         an all() shows the item alone"
    );
}

const INPUT_BESIDE_AN_EXPECTED_VALUE: &str = "def test_literal(name='ann'):\n\
    \x20   assert name == 'ANN'\n\n\
    def test_two(name='ann', other='bob'):\n    assert [name] == [other]\n";

#[test]
fn an_input_on_the_left_beside_an_expected_value_on_the_right_is_the_reading() {
    let values = |index: usize, expected: &str, reading: &str| {
        (
            "returned".to_owned(),
            vec![(index, false)],
            vec![Shown::Values {
                expected: expected.to_owned(),
                reading: reading.to_owned(),
                why: None,
            }],
        )
    };
    assert_eq!(
        watched(
            INPUT_BESIDE_AN_EXPECTED_VALUE,
            "test_input_beside_an_expected_value.py",
            &["test_literal", "test_two"]
        ),
        [values(0, "'ANN'", "'ann'"), values(1, "['bob']", "['ann']"),],
        "the right side is the expected value when it is a literal, or when both sides hold \
         an input"
    );
}

const NO_SIDE_OF_LITERALS_AND_INPUTS: &str = "def test_neither(name='ann'):\n\
    \x20   got = name.upper()\n    assert name.title() == got\n";

#[test]
fn the_right_side_is_the_expected_value_when_no_side_holds_only_literals_and_inputs() {
    assert_eq!(
        watched(
            NO_SIDE_OF_LITERALS_AND_INPUTS,
            "test_no_side_of_literals_and_inputs.py",
            &["test_neither"]
        ),
        [(
            "returned".to_owned(),
            vec![(0, false)],
            vec![Shown::Values {
                expected: "'ANN'".to_owned(),
                reading: "'Ann'".to_owned(),
                why: None,
            }],
        )],
        "the right side is the expected value when neither side is a literal once each input \
         counts as one, and a call on an input on the left is no input"
    );
}

const INPUT_AS_THE_TYPE: &str = "class Outer:\n    class Inner:\n        pass\n\n\n\
    Alias = str\n\n\n\
    def test_alone(kind=Outer.Inner):\n    got = 3\n    assert isinstance(got, kind)\n\n\
    def test_tuple(kind=Outer.Inner):\n    got = 3\n    assert isinstance(got, (kind, str))\n\n\
    def test_union(kind=Outer.Inner):\n    got = 3\n    assert isinstance(got, str | kind)\n\n\
    def test_alias():\n    got = 3\n    assert isinstance(got, Alias)\n";

/// What a test of `INPUT_AS_THE_TYPE` at `index` gave, when its line expects
/// `expected` and reads `3`.
fn reads_three(index: usize, expected: &str) -> (String, Vec<(usize, bool)>, Vec<Shown>) {
    (
        "returned".to_owned(),
        vec![(index, false)],
        vec![Shown::Values {
            expected: expected.to_owned(),
            reading: "3 (int)".to_owned(),
            why: None,
        }],
    )
}

#[test]
fn a_type_of_isinstance_that_holds_an_input_shows_the_class_that_the_input_holds() {
    assert_eq!(
        watched(
            INPUT_AS_THE_TYPE,
            "test_input_as_the_type.py",
            &["test_alone", "test_tuple", "test_union"]
        ),
        [
            reads_three(0, "an instance of Outer.Inner"),
            reads_three(1, "an instance of (Outer.Inner, str)"),
            reads_three(2, "an instance of str | test_input_as_the_type.Outer.Inner"),
        ],
        "the expected line names the class by its __qualname__, a tuple as its classes, and a \
         union by Python's text of it, which names the module"
    );
}

#[test]
fn a_type_of_isinstance_with_no_input_shows_as_the_test_writes_it() {
    assert_eq!(
        watched(
            INPUT_AS_THE_TYPE,
            "test_alias_as_the_type.py",
            &["test_alias"]
        ),
        [reads_three(0, "an instance of Alias")],
        "a type with no input shows its text, and not the __qualname__ of the class it names"
    );
}

/// What a test of `TRIES` gave: the words of each missed `try`, and each verdict in
/// order.
type Missed = (Vec<String>, Vec<(usize, bool)>);

const TRIES: &str = "def test_missed():\n    seen = []\n    try:\n        int('1')\n\
    \x20   except ValueError:\n        seen.append(1)\n    assert seen == [1]\n\n\
    def test_raised():\n    seen = []\n    try:\n        int('x')\n\
    \x20   except ValueError:\n        seen.append(1)\n    assert seen == [1]\n\n\
    def test_finally():\n    seen = []\n    try:\n        int('1')\n\
    \x20   finally:\n        seen.append(1)\n    assert seen == [1]\n";

#[test]
fn a_try_of_one_path_whose_statement_does_not_raise_is_missed_and_its_expectations_read() {
    let tests = ["test_missed", "test_raised", "test_finally"];
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(TRIES, &tests).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_tries.py"), &rewrite)
            .expect("the module loads");
        let seen: Vec<Missed> = tests
            .iter()
            .map(|name| {
                let test = loaded.module().getattr(*name).unwrap();
                let watched = loaded.watch(&NO_READER, || test.call0());
                assert!(watched.result.is_ok(), "{name}: the test returned");
                (watched.missed, watched.readings.in_order)
            })
            .collect();
        assert_eq!(
            seen,
            [
                (
                    vec![
                        "the try at line 3 expects ValueError, \
                         and the statement did not raise it"
                            .to_owned()
                    ],
                    vec![(0, false)]
                ),
                (Vec::new(), vec![(1, true)]),
                (Vec::new(), vec![(2, true)]),
            ],
            "a try of one path misses when its statement does not raise, and the act still \
             reaches its expectations; one whose statement raises, and a try with a finally, \
             miss nothing"
        );
    });
}

/// The expected value, the reading and the why that `shown` holds, as a check
/// of one value shows them.
fn values(shown: Shown) -> (String, String, Option<String>) {
    match shown {
        Shown::Values {
            expected,
            reading,
            why,
        } => (expected, reading, why),
        Shown::Items { heading, .. } => panic!("a check of one value shows no items: {heading}"),
        Shown::Notes(notes) => panic!("a check of one value shows no notes: {notes:?}"),
    }
}

#[test]
fn a_call_that_hands_the_hook_values_that_do_not_match_its_check_panics() {
    let cases = [
        ("one value for a comparison", "_purba_read(0, 1)"),
        ("two values for not", "_purba_read(1, 1, 2)"),
        ("three values", "_purba_read(0, 1, 1, 1)"),
        ("one value for an all()", "_purba_read(2, [1])"),
        (
            "a row of two values for the check of an all()",
            "_purba_read(2, [1], lambda items: ((i, i) for i in items))",
        ),
        ("a second value for no check", "_purba_read(3, 1, 2)"),
        ("one value for an isinstance", "_purba_read(4, 1)"),
        ("one value for a startswith", "_purba_read(5, 'a')"),
        ("one value for an endswith", "_purba_read(6, 'a')"),
    ];
    Python::initialize();
    for (index, (what, call)) in cases.into_iter().enumerate() {
        let text = format!(
            "def test_hand():\n    {call}\n    assert 1 == 1\n    assert not 0\n    \
             assert all(v == 1 for v in [1])\n    assert bool(1)\n    \
             assert isinstance(1, int)\n    assert 'a'.startswith('a')\n    \
             assert 'a'.endswith('a')\n"
        );
        let rewrite = Rewrite::of_source(&text, &["test_hand"]).expect("the source parses");
        let path = PathBuf::from(format!("test_hand_{index}.py"));
        Python::attach(|py| {
            let loaded = purba_assertion::load(py, &path, &rewrite).expect("the module loads");
            let case = loaded.module().getattr("test_hand").unwrap();
            // PyO3 resumes its own `PanicException` as a Rust panic.
            let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                drop(loaded.watch(&NO_READER, || case.call0()));
            }));
            let payload = panicked.expect_err(what);
            let message = payload
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_default();
            assert!(
                message.ends_with("the values do not match the check of the expectation"),
                "{what}: the hook's own panic, not the truth of the value: {message:?}"
            );
        });
    }
}

/// The end of a replay, which panics with its verdict.
struct Ending;

static ENDING: Ending = Ending;

impl Ends for Ending {
    fn end(&self, reached: &Reached<'_, '_>) -> ! {
        panic!("the reader ends with {:?}", reached.verdict())
    }

    fn passed(&self, _py: Python<'_>, _line: usize) -> PyResult<Option<String>> {
        Ok(None)
    }

    fn before(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }

    fn after(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }
}

#[test]
fn a_reader_handed_values_that_do_not_match_its_check_ends_with_raises() {
    Python::initialize();
    let rewrite = Rewrite::of_source(
        "def test_hand():\n    _purba_read(0, 1)\n    assert 1 == 1\n",
        &["test_hand"],
    )
    .expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_hand_alone.py"), &rewrite)
            .expect("the module loads");
        let case = loaded.module().getattr("test_hand").unwrap();
        // PyO3 resumes its own `PanicException` as a Rust panic.
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            drop(loaded.replay(&ENDING, 0, Reads::Alone, || case.call0()));
        }));
        let payload = ended.expect_err("the reader ends");
        let message = payload
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_default();
        assert_eq!(
            message, "the reader ends with Raises",
            "a reader ends with Raises, and not with the truth of the value"
        );
    });
}

/// A module whose class `Loud` records each `repr` in `reprs`: a failed
/// expectation of one value, of each item, of `isinstance` and of `not`, then
/// one of one value, of each item and of `isinstance` that holds. An `any()`
/// that holds keeps the row of each item that it read, and an `all()` keeps
/// none.
const LOUD: &str = "reprs = []\n\n\
    class Loud:\n    def __eq__(self, other):\n        return isinstance(other, Loud)\n\n\
    \x20   def __repr__(self):\n        reprs.append('Loud')\n        return 'Loud()'\n\n\
    def test_one():\n    got = Loud()\n    assert got == 1\n\n\
    def test_each():\n    got = [Loud()]\n    assert all(item == 1 for item in got)\n\n\
    def test_kind():\n    got = Loud()\n    assert isinstance(got, int)\n\n\
    def test_not():\n    got = Loud()\n    assert not got\n\n\
    def test_one_holds():\n    got = Loud()\n    assert got == Loud()\n\n\
    def test_each_holds():\n    got = [Loud()]\n    assert any(item == Loud() for item in got)\n\n\
    def test_kind_holds():\n    got = Loud()\n    assert isinstance(got, Loud)\n";

const LOUD_TESTS: [&str; 7] = [
    "test_one",
    "test_each",
    "test_kind",
    "test_not",
    "test_one_holds",
    "test_each_holds",
    "test_kind_holds",
];

/// How many times a `repr` of `Loud` ran in `loaded`, since the last call.
fn reprs(loaded: &purba_assertion::Loaded<'_>) -> usize {
    let reprs = loaded.module().getattr("reprs").unwrap();
    let count = reprs.len().unwrap();
    reprs.call_method0("clear").unwrap();
    count
}

#[test]
fn a_reader_ends_with_its_verdict_before_any_repr() {
    Python::initialize();
    let rewrite = Rewrite::of_source(LOUD, &LOUD_TESTS).expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_loud_reader.py"), &rewrite)
            .expect("the module loads");
        for (index, name) in [
            (0, "test_one"),
            (1, "test_each"),
            (2, "test_kind"),
            (3, "test_not"),
        ] {
            let case = loaded.module().getattr(name).unwrap();
            let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                drop(loaded.replay(&ENDING, index, Reads::Alone, || case.call0()));
            }));
            let payload = ended.expect_err("the reader ends");
            assert_eq!(
                payload.downcast_ref::<String>().map(String::as_str),
                Some("the reader ends with Fails"),
                "{name}: the reader ends with the verdict of its expectation"
            );
            assert_eq!(reprs(&loaded), 0, "{name}: the reader took no repr");
            let readings = loaded.watch(&NO_READER, || case.call0()).readings;
            assert_eq!(
                readings.in_order,
                [(index, false)],
                "{name}: the case's own process reads the same failure"
            );
            assert!(
                reprs(&loaded) > 0,
                "{name}: the case's own process takes the repr of what the failure shows"
            );
        }
    });
}

#[test]
fn a_reading_that_holds_takes_no_repr() {
    Python::initialize();
    let rewrite = Rewrite::of_source(LOUD, &LOUD_TESTS).expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_loud_holds.py"), &rewrite)
            .expect("the module loads");
        for (index, name) in [
            (4, "test_one_holds"),
            (5, "test_each_holds"),
            (6, "test_kind_holds"),
        ] {
            let case = loaded.module().getattr(name).unwrap();
            let readings = loaded.watch(&NO_READER, || case.call0()).readings;
            assert_eq!(
                readings.in_order,
                [(index, true)],
                "{name}: the expectation holds"
            );
            assert_eq!(
                reprs(&loaded),
                0,
                "{name}: a reading that holds took no repr"
            );
        }
    });
}

/// A module whose check of one value, then of each item, raises.
const RAISES: &str = "class Raising:\n    def __eq__(self, other):\n\
    \x20       raise ValueError('no eq')\n\n\
    def test_one():\n    got = Raising()\n    assert got == 1\n\n\
    def test_each():\n    got = [Raising()]\n    assert all(item == 1 for item in got)\n";

#[test]
fn a_reader_whose_check_raises_ends_with_raises() {
    Python::initialize();
    let rewrite =
        Rewrite::of_source(RAISES, &["test_one", "test_each"]).expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_raising_reader.py"), &rewrite)
            .expect("the module loads");
        for (index, name) in [(0, "test_one"), (1, "test_each")] {
            let case = loaded.module().getattr(name).unwrap();
            let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                drop(loaded.replay(&ENDING, index, Reads::Alone, || case.call0()));
            }));
            let payload = ended.expect_err("the reader ends");
            assert_eq!(
                payload.downcast_ref::<String>().map(String::as_str),
                Some("the reader ends with Raises"),
                "{name}: a reader whose check raises ends with Raises, and not with Fails"
            );
        }
    });
}

const HANDLE: &str = "def test_zero():\n    pass\n\n\
    def test_one():\n    assert 1 == 1\n\n\
    def test_two():\n    try:\n        int('1')\n    except ValueError:\n        pass\n\
    \x20   assert 2 == 2\n    assert 3 == 3\n\n\
    def helper():\n    pass\n";

#[test]
fn the_handle_of_a_test_gives_its_first_expectation_its_tries_and_the_text_of_an_expectation() {
    Python::initialize();
    let rewrite = Rewrite::of_source(HANDLE, &["test_zero", "test_one", "test_two"])
        .expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_handle.py"), &rewrite)
            .expect("the module loads");
        let two = loaded.test("test_two");
        assert_eq!(
            (two.first_expectation(), two.states_expectation()),
            (Some(12), true),
            "the line of its first expectation, and that it states one"
        );
        assert_eq!(
            two.tries(),
            [Try {
                lines: 8..=11,
                except: Some(10..=11),
            }],
            "each try of the test, with the lines of the except of a try of one path"
        );
        let zero = loaded.test("test_zero");
        assert_eq!(
            (
                zero.first_expectation(),
                zero.states_expectation(),
                zero.tries().is_empty()
            ),
            (None, false, true),
            "a test of the rewrite that states no expectation has no first expectation, though \
             the next test states one"
        );
        assert_eq!(
            [two.text(2), two.text(1), two.text(0)],
            ["assert 3 == 3", "assert 2 == 2", "assert 1 == 1"],
            "the text of the expectation of the module at each index, though index 0 is of \
             another test"
        );
        for missing in [3, 9] {
            let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| two.text(missing)));
            assert!(
                read.is_err(),
                "index {missing} names no expectation, and panics, so execution cannot keep a \
                 reading with no text"
            );
        }
        let helper = loaded.test("helper");
        assert_eq!(
            (
                helper.first_expectation(),
                helper.states_expectation(),
                helper.tries().is_empty()
            ),
            (None, false, true),
            "a function that is not a test of the rewrite has no expectation and no try"
        );
    });
}

/// The faults of the form that a call gave, and whether each expectation that
/// it read in order held.
type Faulted = (Vec<(&'static str, String)>, Vec<bool>);

/// What each of `tests` of `source`, loaded as `file`, gave under `readers`.
fn faults(readers: &'static dyn Readers, source: &str, file: &str, tests: &[&str]) -> Vec<Faulted> {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(source, tests).expect("the source parses");
        let loaded =
            purba_assertion::load(py, Path::new(file), &rewrite).expect("the module loads");
        tests
            .iter()
            .map(|name| {
                let test = loaded.module().getattr(*name).unwrap();
                let Watched { form, readings, .. } = loaded.watch(readers, || test.call0());
                let held = readings.in_order.into_iter().map(|(_, held)| held);
                (form, held.collect())
            })
            .collect()
    })
}

/// One fault of `check`, in `words`.
fn fault(check: &'static str, words: &str) -> Vec<(&'static str, String)> {
    vec![(check, words.to_owned())]
}

const ASSERTS: &str = r"def check(user):
    assert user == 'ann'


def check_if(user):
    if user:
        assert user == 'ann'


def test_act():
    data = 1
    assert data == 1
    got = data + 1
    assert got == 2


def test_reach():
    check_if('')
    check_if('ann')
    check_if('')
    assert 1 == 1


def test_holds():
    assert check('ann') is None


def test_fails():
    assert check('bob') is None


def outer(user):
    check(user)


def test_deep():
    outer('ann')
    assert 1 == 1
";

#[test]
fn an_assert_in_the_act_is_a_fault_that_names_the_line_of_the_test_that_reaches_it() {
    let rule = "one test checks one state; check this state in a test of its own";
    assert_eq!(
        faults(
            &NO_READER,
            ASSERTS,
            "test_asserts_in_the_act.py",
            &["test_act", "test_reach", "test_deep"]
        ),
        [
            (
                fault(
                    "assert-before-expectation",
                    &format!("line 12: an assert ran in the act; {rule}")
                ),
                vec![true]
            ),
            (
                fault(
                    "assert-before-expectation",
                    &format!(
                        "line 19 reaches line 7 of check_if, which ran an assert in the act; \
                         {rule}"
                    )
                ),
                vec![true]
            ),
            (
                fault(
                    "assert-before-expectation",
                    &format!(
                        "line 37 reaches line 2 of check, which ran an assert in the act; {rule}"
                    )
                ),
                vec![true]
            ),
        ],
        "an assert before the first expectation is a fault at its line, or at the line of the \
         test that reaches the helper whose assert ran first, through any depth of helpers, and \
         the expectation still reads"
    );
}

#[test]
fn an_assert_inside_a_reading_is_a_fault_whether_it_holds_or_not() {
    let inside = |line| {
        fault(
            "assert-in-reading",
            &format!(
                "line {line} reaches line 2 of check, which asserts inside a reading, \
                 and only an expectation asserts"
            ),
        )
    };
    assert_eq!(
        faults(
            &NO_READER,
            ASSERTS,
            "test_asserts_in_a_reading.py",
            &["test_holds", "test_fails"]
        ),
        [(inside(25), vec![true]), (inside(29), Vec::new())],
        "the assert of check is a fault inside a reading, whether it holds or not; one that \
         does not hold raises, so the reading records no verdict"
    );
}

#[test]
fn a_replay_that_meets_an_assert_inside_its_reading_ends_with_refused() {
    Python::initialize();
    let rewrite = Rewrite::of_source(ASSERTS, &["test_holds"]).expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_asserts_in_a_replay.py"), &rewrite)
            .expect("the module loads");
        let case = loaded.module().getattr("test_holds").unwrap();
        // PyO3 resumes its own `PanicException` as a Rust panic.
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            drop(loaded.replay(&ENDING, 0, Reads::Alone, || case.call0()));
        }));
        let payload = ended.expect_err("the replay ends");
        let message = payload
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_default();
        assert_eq!(
            message, "the reader ends with Refused",
            "a replay ends with Refused at the assert of check, though that assert holds"
        );
    });
}

/// A test of three expectations, each of which names itself in `seen` as the
/// test reads it. An assert of `checked` runs in the reading of the first when
/// `asserts` holds, and the last raises when `raises` holds.
const TURNS: &str = "seen = []\nasserts = []\nraises = []\nmutes = []\nquits = []\n\n\
    class Mute:\n    def __init__(self, error):\n        self.error = error\n\n\
    \x20   def __repr__(self):\n        raise self.error('no repr')\n\n\
    def checked(name):\n    seen.append(name)\n    if asserts:\n        assert name\n\
    \x20   if raises and name == 'last':\n        raise OSError('down')\n\
    \x20   if mutes and name == 'last':\n        return Mute(ValueError)\n\
    \x20   if quits and name == 'last':\n        return Mute(SystemExit)\n    return name\n\n\
    def test_turns():\n    seen.append('act')\n\
    \x20   assert checked('first') == 'first'\n\
    \x20   assert checked('second') == 'other'\n\
    \x20   assert checked('last') == 'none'\n";

/// What a replay of the last expectation of [`TURNS`] tells as it ends, and
/// what the test read before that. `reads` says which expectations the replay
/// reads, and `sets` names a list of the module to fill first.
fn turns(name: &str, reads: Reads, sets: Option<&str>) -> (String, Vec<String>) {
    Python::initialize();
    let rewrite = Rewrite::of_source(TURNS, &["test_turns"]).expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new(name), &rewrite).expect("it loads");
        if let Some(list) = sets {
            let list = loaded.module().getattr(list).unwrap();
            list.call_method1("append", (1,)).unwrap();
        }
        let case = loaded.module().getattr("test_turns").unwrap();
        // PyO3 resumes its own `PanicException` as a Rust panic.
        let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            drop(loaded.replay(&TELLING, 2, reads, || case.call0()));
        }))
        .expect_err("the replay ends");
        let told = payload
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_default();
        let seen = loaded.module().getattr("seen").unwrap();
        (told, seen.extract().unwrap())
    })
}

/// The end of a replay, which panics with what a line of its case would show.
struct Telling;

static TELLING: Telling = Telling;

impl Ends for Telling {
    fn end(&self, reached: &Reached<'_, '_>) -> ! {
        match reached {
            Reached::Fails(judged) => panic!("reads {:?}", judged.reading()),
            Reached::Raises(err) => panic!("raises {:?}", err.map(ToString::to_string)),
            _ => panic!("{:?}", reached.verdict()),
        }
    }

    fn passed(&self, _py: Python<'_>, _line: usize) -> PyResult<Option<String>> {
        Ok(None)
    }

    fn before(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }

    fn after(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }
}

#[test]
fn a_replay_reads_its_own_expectation_alone_or_after_each_one_before_it() {
    let texts = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
    let reads = || r#"reads Some("'last'")"#.to_owned();
    assert_eq!(
        turns("test_turns_alone.py", Reads::Alone, None),
        (reads(), texts(&["act", "last"])),
        "a replay that reads alone runs the act, then its own expectation"
    );
    assert_eq!(
        turns("test_turns_in_order.py", Reads::InOrder, None),
        (reads(), texts(&["act", "first", "second", "last"])),
        "a replay in order reads each expectation as the case did, and goes on after one that \
         does not hold"
    );
}

#[test]
fn a_replay_hands_on_the_raise_that_kept_its_verdict_away() {
    for (name, reads) in [
        ("test_turns_raise_alone.py", Reads::Alone),
        ("test_turns_raise_in_order.py", Reads::InOrder),
    ] {
        let (told, _) = turns(name, reads, Some("raises"));
        assert_eq!(
            told, r#"raises Some("OSError: down")"#,
            "{reads:?}: the reading of its own expectation raised"
        );
    }
}

#[test]
fn a_replay_whose_value_has_no_repr_still_ends_with_its_verdict() {
    for (name, sets, reading) in [
        (
            "test_turns_mute.py",
            "mutes",
            r#"reads Some("(repr raised ValueError: no repr)")"#,
        ),
        ("test_turns_quit.py", "quits", "reads None"),
    ] {
        assert_eq!(
            turns(name, Reads::Alone, Some(sets)).0,
            reading,
            "{sets}: the expectation did not hold, whatever its `repr` raised"
        );
    }
}

#[test]
fn a_replay_in_order_that_meets_an_assert_before_its_own_expectation_ends_with_no_verdict() {
    assert_eq!(
        turns("test_turns_assert_alone.py", Reads::Alone, Some("asserts")).0,
        "Refused",
        "the assert runs in the reading of the replay's own expectation"
    );
    assert_eq!(
        turns(
            "test_turns_assert_before.py",
            Reads::InOrder,
            Some("asserts")
        )
        .0,
        "raises None",
        "the assert runs in the reading of the first expectation, and the replay reads the last"
    );
}

/// A module whose tests and helpers enter each piece of the kit, and a class
/// that only copies the attribute that the kit's pieces once carried.
const PIECES: &str = r"import contextlib
import threading
import warnings

from purba import raises, warns


class Forged:
    __purba_piece__ = 'raises'

    def __enter__(self):
        return self

    def __exit__(self, kind, value, traceback):
        return False


class Closed(Exception):
    pass


def expect_closed():
    with raises(Closed):
        raise Closed('the shop is closed')


def expect_old():
    with warns(DeprecationWarning):
        warnings.warn('old', DeprecationWarning)


def expect_missed():
    with raises(KeyError):
        int('1')


def refuses():
    with raises(Closed):
        raise Closed('the shop is closed')
    return True


def calm():
    with contextlib.nullcontext(1) as one:
        return one


def expect_forged():
    with Forged():
        pass


class Shop:
    def __enter__(self):
        return self

    def __exit__(self, *exc):
        expect_closed()
        return False


def test_raises():
    expect_closed()
    assert 1 == 1


def test_warns():
    expect_old()
    assert 1 == 1


def test_missed():
    expect_missed()
    assert 1 == 1


def test_reading():
    assert refuses() is True


def test_calm():
    got = calm()
    expect_old()
    assert got == 1


def test_forged():
    expect_forged()
    expect_old()
    got = 1
    assert got == 1


def test_cleanup():
    with Shop():
        got = 1
    expect_old()
    assert got == 1


def test_thread():
    thread = threading.Thread(target=expect_closed)
    thread.start()
    thread.join()
    expect_old()
    got = 1
    assert got == 1


def test_after():
    seen = []
    with raises(ValueError):
        int('x')
    seen.append(1)
    assert seen == [1]


def test_piece_after_piece():
    with raises(ValueError):
        int('x')
    with raises(ValueError):
        int('y')
    assert 1 == 1


def test_after_warns():
    seen = []
    with warns(DeprecationWarning):
        warnings.warn('old', DeprecationWarning)
    seen.append(1)
    assert seen == [1]


def test_after_forged():
    seen = []
    with Forged():
        pass
    seen.append(1)
    assert seen == [1]


def test_assert_in_raises():
    with raises(ValueError):
        assert int('x') == 1
    assert 1 == 1


def test_assert_in_warns():
    with warns(DeprecationWarning):
        assert warnings.warn('old', DeprecationWarning) is None
    assert 1 == 1


def test_only_assert_in_raises():
    with raises(ValueError):
        assert int('x') == 1


def warn_then_raise():
    warnings.warn('old', DeprecationWarning)
    raise ValueError('bad')


def test_assert_in_two_pieces():
    with warns(DeprecationWarning):
        with raises(ValueError):
            assert warn_then_raise() == 1
    assert 1 == 1
";

/// The warning filters belong to the one interpreter of this binary, and each
/// test that enters a `warns` sets them, so those tests take this lock first.
static FILTERS: Mutex<()> = Mutex::new(());

/// What each of `tests` of `PIECES`, loaded as `file`, gave, with the kit's
/// pieces in reach of `import purba`.
fn pieces(file: &str, tests: &[&str]) -> Vec<Faulted> {
    let _filters = FILTERS.lock().unwrap_or_else(PoisonError::into_inner);
    Python::initialize();
    Python::attach(kit_in_reach);
    faults(&NO_READER, PIECES, file, tests)
}

/// Puts the kit's pieces in reach of `import purba`.
fn kit_in_reach(py: Python<'_>) {
    let purba = PyModule::new(py, "purba").expect("Python makes a module");
    purba_kit::add(&purba).expect("the module takes each piece");
    py.import("sys")
        .and_then(|sys| sys.getattr("modules"))
        .and_then(|modules| modules.set_item("purba", purba))
        .expect("sys.modules takes the kit");
}

/// The faults of the form that a call gave, and each expectation that it left
/// to a replay.
type Replayed = (Vec<(&'static str, String)>, Vec<usize>);

/// What each of `tests` of `source`, loaded as `file` with the kit's pieces in
/// reach, gave under readers that leave each later expectation to a replay.
fn replays(source: &str, file: &str, tests: &[&str]) -> Vec<Replayed> {
    let _filters = FILTERS.lock().unwrap_or_else(PoisonError::into_inner);
    Python::initialize();
    Python::attach(|py| {
        kit_in_reach(py);
        let rewrite = Rewrite::of_source(source, tests).expect("the source parses");
        let loaded =
            purba_assertion::load(py, Path::new(file), &rewrite).expect("the module loads");
        tests
            .iter()
            .map(|name| {
                let test = loaded.module().getattr(*name).unwrap();
                let Watched { form, readings, .. } = loaded.watch(&NO_READER, || test.call0());
                (form, readings.replay)
            })
            .collect()
    })
}

/// The fault of an assert at `line` of the test's own body that ran in the act.
fn act(line: usize) -> Vec<(&'static str, String)> {
    fault(
        "assert-before-expectation",
        &format!(
            "line {line}: an assert ran in the act; one test checks one state; \
             check this state in a test of its own"
        ),
    )
}

#[test]
fn an_assert_that_is_the_one_statement_of_a_piece_is_an_assert_in_the_act() {
    let tests = [
        "test_assert_in_raises",
        "test_assert_in_warns",
        "test_only_assert_in_raises",
        "test_assert_in_two_pieces",
    ];
    assert_eq!(
        replays(PIECES, "test_asserts_in_pieces.py", &tests),
        [
            (act(144), vec![]),
            (act(150), vec![]),
            (act(156), vec![]),
            (act(167), vec![])
        ],
        "an assert that is the one statement of a raises or a warns is an assert in the act, \
         with or without an expectation after it, and inside a raises that a warns holds; no \
         test reads a second expectation after the piece, so the readers that give a replay \
         leave none"
    );
}

/// A module whose two tests each assert in a piece, a `raises` and then a
/// `warns`, through a helper that asserts too, and read two expectations
/// after it. The second does not hold.
const ACT_THEN_TWO: &str = r"import warnings

from purba import raises, warns


def lend(shelf):
    assert shelf == []
    shelf.append('Dune')
    raise ValueError('closed')


def retire(shelf):
    assert shelf == []
    shelf.append('Dune')
    warnings.warn('old', DeprecationWarning)
    return 1


def test_raises_then_two():
    shelf = []
    with raises(ValueError):
        assert lend(shelf) == 1
    assert shelf == ['Dune']
    assert len(shelf) == 2


def test_warns_then_two():
    shelf = []
    with warns(DeprecationWarning):
        assert retire(shelf) == 1
    assert shelf == ['Dune']
    assert len(shelf) == 2
";

#[test]
fn an_assert_in_a_piece_leaves_the_readers_to_the_first_expectation_after_it() {
    assert_eq!(
        replays(
            ACT_THEN_TWO,
            "test_act_then_two.py",
            &["test_raises_then_two", "test_warns_then_two"]
        ),
        [(act(22), vec![2]), (act(30), vec![5])],
        "the assert in the piece runs in the act, so the expectation after the piece is the \
         first, and the readers that give a replay leave the second to a replay"
    );
}

#[test]
fn a_replay_runs_the_assert_in_a_piece_and_ends_with_the_verdict_of_its_own_expectation() {
    let tests = [("test_raises_then_two", 2), ("test_warns_then_two", 5)];
    let _filters = FILTERS.lock().unwrap_or_else(PoisonError::into_inner);
    Python::initialize();
    let ended: Vec<String> = Python::attach(|py| {
        kit_in_reach(py);
        let names = tests.map(|(name, _)| name);
        let rewrite = Rewrite::of_source(ACT_THEN_TWO, &names).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_act_in_a_replay.py"), &rewrite)
            .expect("the module loads");
        tests
            .iter()
            .map(|(name, index)| {
                let case = loaded.module().getattr(*name).unwrap();
                // PyO3 resumes its own `PanicException` as a Rust panic.
                let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    drop(loaded.replay(&ENDING, *index, Reads::Alone, || case.call0()));
                }))
                .expect_err("the replay ends");
                payload
                    .downcast_ref::<String>()
                    .cloned()
                    .unwrap_or_default()
            })
            .collect()
    });
    assert_eq!(
        ended,
        ["the reader ends with Fails", "the reader ends with Fails"],
        "a replay of the second expectation after the piece runs the assert in the piece, so \
         the piece holds; that assert opens no reading, so the assert of its helper ends no \
         replay, and neither does its verdict; the replay ends with the verdict of its own \
         expectation"
    );
}

#[test]
fn a_piece_that_a_helper_enters_is_a_fault_unless_a_cleanup_or_a_thread_enters_it() {
    let helper = |reaches, piece, line, name| {
        fault(
            "piece-in-helper",
            &format!(
                "line {reaches} reaches the {piece} at line {line} of {name}, \
                 and a raises or a warns sits in the test's body"
            ),
        )
    };
    let (forms, reads): (Vec<_>, Vec<_>) = pieces(
        "test_pieces_in_helpers.py",
        &[
            "test_raises",
            "test_warns",
            "test_missed",
            "test_reading",
            "test_calm",
            "test_forged",
            "test_cleanup",
            "test_thread",
        ],
    )
    .into_iter()
    .unzip();
    assert_eq!(
        forms,
        [
            helper(63, "raises", 23, "expect_closed"),
            helper(68, "warns", 28, "expect_old"),
            helper(73, "raises", 33, "expect_missed"),
            fault(
                "piece-in-reading",
                "line 78 reaches the raises at line 38 of refuses inside a reading, \
                 and a raises or a warns sits in the test's body"
            ),
            helper(83, "warns", 28, "expect_old"),
            helper(89, "warns", 28, "expect_old"),
            helper(97, "warns", 28, "expect_old"),
            helper(105, "warns", 28, "expect_old"),
        ],
        "a raises, a warns and a raises that fails each give the line of the test and of the \
         helper, and inside a reading the check is another; a manager that is no piece, a \
         class that only copies the attribute that the pieces once carried, a piece that the \
         cleanup of a with enters and one that a thread enters are let through, so the fault \
         names the piece that the act enters after them"
    );
    assert_eq!(
        reads,
        [
            vec![true],
            vec![true],
            Vec::new(),
            vec![true],
            vec![true],
            vec![true],
            vec![true],
            vec![true]
        ],
        "each case reads its expectation, which holds, but the raises that fails ends its case \
         before it"
    );
}

#[test]
fn a_line_or_a_piece_after_a_piece_that_held_is_a_fault() {
    let after = |line, piece, at| {
        fault(
            "act-after-piece",
            &format!(
                "line {line} ran after the {piece} at line {at}, \
                 and a raises or a warns ends the act"
            ),
        )
    };
    assert_eq!(
        pieces(
            "test_act_after_pieces.py",
            &[
                "test_after",
                "test_piece_after_piece",
                "test_after_warns",
                "test_after_forged"
            ]
        ),
        [
            (after(114, "raises", 112), vec![true]),
            (after(121, "raises", 119), vec![true]),
            (after(130, "warns", 128), vec![true]),
            (Vec::new(), vec![true]),
        ],
        "a line after a raises that swallowed its raise, a second piece, and a line after a \
         warns that held are each a fault that names the piece; a line after a class that only \
         copies the attribute that the pieces once carried is none"
    );
}

#[test]
fn a_name_of_the_test_that_holds_an_iterator_is_a_fault_and_one_that_the_check_makes_is_not() {
    assert_eq!(
        faults(
            &NO_READER,
            "def test_iterator():\n    it = iter([1, 2])\n    assert list(it) == [1, 2]\n\n\
             def test_list():\n    rows = [1, 2]\n    assert list(iter(rows)) == [1, 2]\n",
            "test_iterators.py",
            &["test_iterator", "test_list"]
        ),
        [
            (
                fault(
                    "iterator-read",
                    "line 3 reads it, an iterator that one reading empties; \
                     make it a list in the act"
                ),
                vec![true]
            ),
            (Vec::new(), vec![true]),
        ],
        "a name of the test that holds an iterator is a fault; an iterator that the check makes \
         is not, and each expectation reads"
    );
}

/// A module whose tests read only inputs that no act can change, or read more.
const IMMUTABLE: &str = r"from collections import namedtuple

TABLE = {'Foo_Bar': 'foo_bar'}
Point = namedtuple('Point', 'x y')


class Name(str):
    pass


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


def test_subclass(decl=Name('Foo_Bar')):
    assert decl == 'Foo_Bar'


def test_point(point=Point(1, 2)):
    assert point == (1, 2)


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
";

#[test]
fn an_expectation_that_reads_only_inputs_that_no_act_can_change_is_a_fault() {
    let tests = [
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
        "test_subclass",
        "test_point",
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
    ];
    let refused = |line, name, a| {
        fault(
            "immutable-input",
            &format!(
                "line {line} reads {name}, {a} that no act can change; read what the act made"
            ),
        )
    };
    let (seen, reads): (Vec<_>, Vec<_>) =
        faults(&NO_READER, IMMUTABLE, "test_immutable_inputs.py", &tests)
            .into_iter()
            .unzip();
    assert_eq!(
        seen[..15],
        [
            refused(16, "decl", "a str"),
            refused(20, "decl", "a str"),
            refused(24, "decl", "a str"),
            refused(28, "pair", "a tuple"),
            refused(32, "empty", "a tuple"),
            refused(36, "data", "a bytes"),
            refused(40, "count", "an int"),
            refused(44, "share", "a float"),
            refused(48, "flag", "a bool"),
            refused(52, "value", "a NoneType"),
            refused(56, "word", "a str"),
            refused(60, "code", "a str"),
            refused(66, "decl", "a str"),
            refused(70, "decl", "a Name"),
            refused(74, "point", "a Point"),
        ],
        "an expectation, the first of its test or a later one, whose each input holds a str, \
         bytes, an int, a float, a bool, None, or a tuple of such values, or a subclass of str \
         or of tuple, is a fault, and the fault names its first input in source order and the \
         class of its value; len, isinstance and eval are no read"
    );
    assert!(
        seen[15..].iter().all(Vec::is_empty),
        "a list at any depth, a frozenset, a complex, a name of the act, a name of the module, \
         a builtin that the test or its module binds, and a parameter that the body binds \
         again each free the expectation, beside an input too: {:?}",
        &seen[15..]
    );
    assert!(
        reads
            .iter()
            .all(|read| !read.is_empty() && read.iter().all(|held| *held)),
        "each case reads each of its expectations in order, and each holds: {reads:?}"
    );
}

/// A module whose tests compare an input to an `approx`.
const APPROX_INPUTS: &str = r"import purba as p
from purba import approx

OFFSET = 0.0


def test_float(value=0.3, want=0.3):
    assert value == want


def test_given(value=0.3, want=approx(0.3, abs=1e-9)):
    assert value == want


def test_flipped(value=0.3, want=approx(0.3, abs=1e-9)):
    assert want == value


def test_int(value=3, want=approx(3, abs=1e-9)):
    assert want == value


def test_deep(value=(1, 0.3), want=(1, approx(0.3, abs=1e-9))):
    assert value == want


def test_written(value=0.3):
    assert value == approx(0.3, abs=1e-9)


def test_through_the_module(value=0.3):
    assert value == p.approx(0.3, abs=1e-9)


def test_act(value=0.3, want=approx(0.3, abs=1e-9)):
    got = value + 0.0
    assert got == want


def test_name(value=0.3):
    assert approx(0.3, abs=1e-9) == value + OFFSET


def test_own(value=0.3):
    approx = float
    assert approx(value) == 0.3


helpers = type(p)('helpers')
helpers.approx = approx
helpers.act = abs


def test_helper(value=0.3):
    assert helpers.act(value) == approx(0.3, abs=1e-9)
";

#[test]
fn an_expectation_that_reads_only_inputs_is_a_fault_beside_an_approx_too() {
    let tests = [
        "test_float",
        "test_given",
        "test_flipped",
        "test_int",
        "test_deep",
        "test_written",
        "test_through_the_module",
        "test_act",
        "test_name",
        "test_own",
        "test_helper",
    ];
    let refused = |line, name, a| {
        fault(
            "immutable-input",
            &format!(
                "line {line} reads {name}, {a} that no act can change; read what the act made"
            ),
        )
    };
    Python::initialize();
    Python::attach(kit_in_reach);
    let seen: Vec<_> = faults(&NO_READER, APPROX_INPUTS, "test_approx_inputs.py", &tests)
        .into_iter()
        .map(|(form, _)| form)
        .collect();
    assert_eq!(
        seen,
        [
            refused(8, "value", "a float"),
            refused(12, "value", "a float"),
            refused(16, "want", "a float"),
            refused(20, "want", "an int"),
            refused(24, "value", "a tuple"),
            refused(28, "value", "a float"),
            refused(32, "value", "a float"),
            vec![],
            vec![],
            vec![],
            vec![],
        ],
        "an approx counts as the number that it holds, and a name that holds the kit's approx \
         or its module reads nothing; a name of the act, a name of the module, an own approx \
         and another module that holds the kit's approx each free the expectation"
    );
}

#[test]
fn a_check_of_each_item_that_reads_no_item_is_a_fault_unless_it_is_an_any() {
    assert_eq!(
        faults(
            &NO_READER,
            "def test_all():\n    xs = []\n    assert all(x == 1 for x in xs)\n\n\
             def test_some():\n    xs = [1]\n    assert all(x == 1 for x in xs)\n\n\
             def test_any():\n    xs = []\n    assert any(x == 1 for x in xs)\n",
            "test_no_items.py",
            &["test_all", "test_some", "test_any"]
        ),
        [
            (
                fault(
                    "no-item",
                    "line 3 checks each item of xs, and xs holds no item"
                ),
                vec![true]
            ),
            (Vec::new(), vec![true]),
            (Vec::new(), vec![false]),
        ],
        "an all() that reads no item is a fault; an all() that reads an item, and an any(), \
         which fails on no item, are not; each expectation reads"
    );
}

/// Readers whose process keeps each call around a reading.
struct Around(Mutex<Vec<String>>);

static AROUND: Around = Around(Mutex::new(Vec::new()));

impl Around {
    fn note(&self, call: String) {
        self.0.lock().unwrap().push(call);
    }
}

impl Ends for Around {
    fn end(&self, _reached: &Reached<'_, '_>) -> ! {
        unreachable!("no process is a reader")
    }

    fn passed(&self, _py: Python<'_>, _line: usize) -> PyResult<Option<String>> {
        Ok(None)
    }

    fn before(&self, _py: Python<'_>, text: &str) -> PyResult<()> {
        self.note(format!("before {text}"));
        Ok(())
    }

    fn after(&self, _py: Python<'_>, text: &str) -> PyResult<()> {
        self.note(format!("after {text}"));
        Ok(())
    }
}

impl Readers for Around {
    fn alone(&self, _py: Python<'_>, _later: Range<usize>) -> PyResult<Alone> {
        Ok(Alone::Replay)
    }
}

#[test]
fn the_process_hears_of_each_reading_and_no_end_of_one_that_raises() {
    drop(faults(
        &AROUND,
        "class Odd:\n    def __eq__(self, other):\n        raise ValueError\n\n\
         def test_two():\n    got = 1\n    assert got == 1\n    assert got == 2\n\n\
         def test_value():\n    got = 'x'\n    assert int(got) == 1\n\n\
         def test_comparison():\n    got = Odd()\n    assert got == 3\n",
        "test_around.py",
        &["test_two", "test_value", "test_comparison"],
    ));

    assert_eq!(
        *AROUND.0.lock().unwrap(),
        [
            "before assert got == 1",
            "after assert got == 1",
            "before assert got == 2",
            "after assert got == 2",
            "before assert int(got) == 1",
            "before assert got == 3",
        ],
        "an expectation that does not hold ends its reading, and one that raises, in its value \
         or in its comparison, does not"
    );
}

/// Readers whose process says, at each step of the act, that the case replaced
/// the hook `sys.excepthook`.
struct Replacing;

static REPLACING: Replacing = Replacing;

impl Ends for Replacing {
    fn end(&self, _reached: &Reached<'_, '_>) -> ! {
        unreachable!("no process is a reader")
    }

    fn passed(&self, _py: Python<'_>, _line: usize) -> PyResult<Option<String>> {
        Ok(None)
    }

    fn before(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }

    fn after(&self, _py: Python<'_>, _text: &str) -> PyResult<()> {
        Ok(())
    }
}

impl Readers for Replacing {
    fn alone(&self, _py: Python<'_>, _later: Range<usize>) -> PyResult<Alone> {
        Ok(Alone::Replay)
    }

    fn replaced(&self, _py: Python<'_>) -> Option<Replaced> {
        Some(Replaced::Hook("sys.excepthook"))
    }
}

#[test]
fn a_step_of_the_act_after_which_the_process_names_a_replacement_is_a_fault() {
    assert_eq!(
        faults(
            &REPLACING,
            "def test_step():\n    got = 1\n    assert got == 1\n\n\
             def test_first():\n    assert [] == []\n",
            "test_replaced.py",
            &["test_step", "test_first"]
        ),
        [
            (
                fault(
                    "hook-replaced",
                    "line 2 replaced sys.excepthook, and a test keeps purba's hooks"
                ),
                vec![true]
            ),
            (Vec::new(), vec![true]),
        ],
        "the first step of the act after which the process names what the case replaced is a \
         fault, at the line of that step; a test with no step before its first expectation \
         asks the process nothing"
    );
}

#[test]
fn a_piece_asks_the_process_at_its_exit_what_the_case_replaced() {
    let _filters = FILTERS.lock().unwrap_or_else(PoisonError::into_inner);
    Python::initialize();
    Python::attach(kit_in_reach);
    let replaced = |line: usize| {
        fault(
            "hook-replaced",
            &format!("line {line} replaced sys.excepthook, and a test keeps purba's hooks"),
        )
    };
    assert_eq!(
        faults(
            &REPLACING,
            "from purba import raises\n\n\n\
             def test_raises():\n    with raises(ZeroDivisionError):\n        1 // 0\n    \
             assert [] == []\n\n\n\
             def test_assert():\n    with raises(ZeroDivisionError):\n        \
             assert 1 // 0 == 0\n    assert [] == []\n",
            "test_replaced_in_piece.py",
            &["test_raises", "test_assert"]
        ),
        [
            (replaced(5), vec![true]),
            ([act(12), replaced(11)].concat(), vec![true]),
        ],
        "no step follows a statement that raises, or an assert, inside a piece, so the exit of \
         the piece asks the process what the case replaced, at the line of its with"
    );
}

#[test]
fn a_piece_that_fails_asks_the_process_before_its_cleanup() {
    let _filters = FILTERS.lock().unwrap_or_else(PoisonError::into_inner);
    Python::initialize();
    Python::attach(kit_in_reach);
    let [(form, _)] = faults(
        &REPLACING,
        "from purba import raises\n\n\n\
         def test_fails():\n    with raises(ZeroDivisionError):\n        assert 1 == 1\n    \
         assert [] == []\n",
        "test_replaced_in_a_failed_piece.py",
        &["test_fails"],
    )
    .try_into()
    .expect("one test gives one result");
    assert_eq!(
        form,
        [
            act(6),
            fault(
                "hook-replaced",
                "line 5 replaced sys.excepthook, and a test keeps purba's hooks"
            )
        ]
        .concat(),
        "a piece that fails ends the case in its cleanup, so the exit asks the process what \
         the case replaced before that cleanup"
    );
}

#[test]
fn a_with_that_swallows_a_raise_records_the_next_line_at_any_depth_of_its_body() {
    Python::initialize();
    let rewrite = Rewrite::of_source(
        "import contextlib\n\n\n\
         def test_nested():\n    seen = []\n    with contextlib.suppress(ValueError):\n        \
         with contextlib.nullcontext():\n            int('x')\n            seen.append(1)\n    \
         assert seen == []\n",
        &["test_nested"],
    )
    .expect("the source parses");
    Python::attach(|py| {
        let loaded = purba_assertion::load(py, Path::new("test_swallows.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_nested").unwrap();
        let Watched {
            result, swallowed, ..
        } = loaded.watch(&NO_READER, || test.call0());
        assert!(result.is_ok(), "the test returned: {result:?}");
        assert_eq!(
            swallowed,
            [Swallowed {
                with: 6,
                skipped: 9,
                last: 9,
                piece: false,
            }],
            "the line that did not run is the next statement at any depth of the with's body, \
             inside the nested with"
        );
    });
}
