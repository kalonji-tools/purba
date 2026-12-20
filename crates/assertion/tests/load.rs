use purba_assertion::{Readers, Readings, Rewrite, Try, Verdict, Watched};
use purba_errors::Shown;
use pyo3::Python;
use pyo3::exceptions::{PyImportError, PyIndexError, PyNameError, PySystemExit};
use pyo3::types::{PyAnyMethods, PyModule, PyModuleMethods};
use std::fs;
use std::path::{Path, PathBuf};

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
                "test_local_assign.py",
                "def test_x():\n    _purba_ran = None\n",
            ),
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

/// Readers that a test of the hook needs: none, since a Python thread always
/// seems alive.
struct NoReader;

static NO_READER: NoReader = NoReader;

impl Readers for NoReader {
    fn threaded(&self, _py: Python<'_>) -> bool {
        true
    }

    fn fork(&self, _py: Python<'_>) -> std::io::Result<Option<i32>> {
        unreachable!("a process with a thread forks no reader")
    }

    fn wait(&self, _pid: i32) -> Option<Verdict> {
        unreachable!("a process with a thread forks no reader")
    }

    fn end(&self, _verdict: Verdict) -> ! {
        unreachable!("no process is a reader")
    }
}

/// Readers that never fork: each looks forked, and gives `Fails`.
struct Failing;

static FAILING: Failing = Failing;

impl Readers for Failing {
    fn threaded(&self, _py: Python<'_>) -> bool {
        false
    }

    fn fork(&self, _py: Python<'_>) -> std::io::Result<Option<i32>> {
        Ok(Some(1))
    }

    fn wait(&self, _pid: i32) -> Option<Verdict> {
        Some(Verdict::Fails)
    }

    fn end(&self, _verdict: Verdict) -> ! {
        unreachable!("no process is a reader")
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
fn a_python_thread_alive_at_the_first_expectation_leaves_the_case_with_no_reader() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(EXPECTS, &["test_three"]).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_threaded.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_three").unwrap();
        let readings = loaded.watch(&NO_READER, || test.call0()).readings;
        assert_eq!(readings.alone, [], "no reader, so no verdict alone");
        assert_eq!(
            readings.in_order,
            [(0, true), (1, true), (2, false)],
            "each expectation in order"
        );
    });
}

/// Readers of a case whose process holds a descriptor that it opened, with no
/// Python thread alive.
struct Opened;

static OPENED: Opened = Opened;

impl Readers for Opened {
    fn threaded(&self, _py: Python<'_>) -> bool {
        false
    }

    fn opened(&self) -> bool {
        true
    }

    fn fork(&self, _py: Python<'_>) -> std::io::Result<Option<i32>> {
        unreachable!("a case that holds a descriptor it opened forks no reader")
    }

    fn wait(&self, _pid: i32) -> Option<Verdict> {
        unreachable!("a case that holds a descriptor it opened forks no reader")
    }

    fn end(&self, _verdict: Verdict) -> ! {
        unreachable!("no process is a reader")
    }
}

#[test]
fn a_descriptor_that_the_case_opened_leaves_each_later_expectation_to_a_replay() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(EXPECTS, &["test_three"]).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_opened.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_three").unwrap();
        let readings = loaded.watch(&OPENED, || test.call0()).readings;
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

/// Readers of a case whose process holds a shared mapping that it made, with no
/// Python thread alive and no descriptor that it opened.
struct Mapped;

static MAPPED: Mapped = Mapped;

impl Readers for Mapped {
    fn threaded(&self, _py: Python<'_>) -> bool {
        false
    }

    fn mapped(&self) -> bool {
        true
    }

    fn fork(&self, _py: Python<'_>) -> std::io::Result<Option<i32>> {
        unreachable!("a case that holds a shared mapping it made forks no reader")
    }

    fn wait(&self, _pid: i32) -> Option<Verdict> {
        unreachable!("a case that holds a shared mapping it made forks no reader")
    }

    fn end(&self, _verdict: Verdict) -> ! {
        unreachable!("no process is a reader")
    }
}

#[test]
fn a_shared_mapping_that_the_case_made_leaves_each_later_expectation_to_a_replay() {
    Python::initialize();
    Python::attach(|py| {
        let rewrite = Rewrite::of_source(EXPECTS, &["test_three"]).expect("the source parses");
        let loaded = purba_assertion::load(py, Path::new("test_mapped.py"), &rewrite)
            .expect("the module loads");
        let test = loaded.module().getattr("test_three").unwrap();
        let readings = loaded.watch(&MAPPED, || test.call0()).readings;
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

#[test]
fn a_module_that_binds_the_expectation_hook_does_not_load() {
    Python::initialize();
    Python::attach(|py| {
        let err = purba_assertion::load(
            py,
            Path::new("test_binds_read.py"),
            &source("_purba_read = None\n"),
        )
        .err()
        .expect("the module binds the hook");
        assert!(
            err.is_instance_of::<PyNameError>(py),
            "NameError, not {err}"
        );
        assert_eq!(
            err.value(py).to_string(),
            "test_binds_read.py binds _purba_read, the name of purba's expectation hook",
            "the error names the hook"
        );
    });
}

/// Readers whose fork the operating system refuses.
struct Refusing;

static REFUSING: Refusing = Refusing;

impl Readers for Refusing {
    fn threaded(&self, _py: Python<'_>) -> bool {
        false
    }

    fn fork(&self, _py: Python<'_>) -> std::io::Result<Option<i32>> {
        Err(std::io::Error::other("no process left"))
    }

    fn wait(&self, _pid: i32) -> Option<Verdict> {
        unreachable!("no fork took place")
    }

    fn end(&self, _verdict: Verdict) -> ! {
        unreachable!("no process is a reader")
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
            Some("purba cannot fork to read an expectation alone: no process left"),
            "the refusal, with the operating system's error"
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
    ];
    Python::initialize();
    for (index, (what, call)) in cases.into_iter().enumerate() {
        let text = format!(
            "def test_hand():\n    {call}\n    assert 1 == 1\n    assert not 0\n    \
             assert all(v == 1 for v in [1])\n    assert bool(1)\n"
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

/// Readers of a replay, whose `end` panics with its verdict.
struct Ending;

static ENDING: Ending = Ending;

impl Readers for Ending {
    fn threaded(&self, _py: Python<'_>) -> bool {
        unreachable!("a replay forks no reader")
    }

    fn fork(&self, _py: Python<'_>) -> std::io::Result<Option<i32>> {
        unreachable!("a replay forks no reader")
    }

    fn wait(&self, _pid: i32) -> Option<Verdict> {
        unreachable!("a replay forks no reader")
    }

    fn end(&self, verdict: Verdict) -> ! {
        panic!("the reader ends with {verdict:?}")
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
            drop(loaded.replay(&ENDING, 0, || case.call0()));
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

const HANDLE: &str = "def test_zero():\n    pass\n\n\
    def test_one():\n    assert 1 == 1\n\n\
    def test_two():\n    try:\n        int('1')\n    except ValueError:\n        pass\n\
    \x20   assert 2 == 2\n    assert 3 == 3\n\n\
    def helper():\n    pass\n";

#[test]
fn the_handle_of_a_test_gives_its_first_expectation_its_tries_and_the_texts_it_read() {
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
            two.texts([2, 1, 2, 0, 9]),
            [
                (0, "assert 1 == 1".to_owned()),
                (1, "assert 2 == 2".to_owned()),
                (2, "assert 3 == 3".to_owned()),
            ],
            "the text of each expectation of the module at an index, once each, in the order of \
             the indexes, as execution reads them today; an index of no expectation gives nothing"
        );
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
