use std::ffi::CStr;

use purba_fixtures::{Inputs, Unbuilt, Undoing};
use pyo3::types::{PyAnyMethods, PyModule};
use pyo3::{Bound, PyAny, PyErr, Python};

/// The module of the tests. `sample` and `discard` of `First` and `Second`
/// write their names to `LOG`.
const CASES: &CStr = c"
from purba import Checkpoints, Fingerprints, Samples, use

LOG = []

def one():
    return 1

def boom():
    raise ValueError('boom')

class First(Samples[str], Fingerprints[str]):
    def sample(self):
        LOG.append('First.sample')
        return 'first'

    def discard(self, value, /):
        LOG.append('First.discard')

    def fingerprint(self, value, /):
        return value

class Second(Samples[str], Fingerprints[str]):
    def sample(self):
        LOG.append('Second.sample')
        return 'second'

    def discard(self, value, /):
        LOG.append('Second.discard')

    def fingerprint(self, value, /):
        return value

class Leaky(Checkpoints[list, int], Fingerprints[list]):
    def open(self):
        return []

    def checkpoint(self, value, /):
        return 0

    def restore(self, value, mark, /):
        value.append('left')

    def fingerprint(self, value, /):
        return list(value)

def test_used(n: int = use(one), first: str = use(First)):
    pass

def test_no_default(n):
    pass

def test_raised(n: int = use(boom)):
    pass

def test_two(first: str = use(First), second: str = use(Second)):
    pass

def test_leaky(rows: list = use(Leaky)):
    pass

def test_later(rows: list = use(Leaky)):
    pass
";

/// Runs `check` on a module of `CASES` in `cases.py`, named `name`, once a
/// module `purba` that holds the kit sits in `sys.modules`. Each test names a
/// module of its own, so it keeps a `LOG` of its own: `from_code` runs the
/// code again in a module that was already imported under its name.
///
/// <https://github.com/PyO3/pyo3/blob/v0.29.2/src/types/module.rs#L194>
/// <https://docs.python.org/3.12/c-api/import.html#c.PyImport_ExecCodeModule>
fn with_cases(name: &CStr, check: impl FnOnce(&Bound<'_, PyModule>)) {
    Python::initialize();
    Python::attach(|py| {
        let purba = PyModule::new(py, purba_kit::MODULE).expect("Python makes a module purba");
        purba_kit::add(&purba).expect("the kit adds each piece to purba");
        py.import("sys")
            .and_then(|sys| sys.getattr("modules"))
            .and_then(|modules| modules.set_item(purba_kit::MODULE, &purba))
            .expect("sys.modules takes purba");
        let cases = PyModule::from_code(py, CASES, c"cases.py", name)
            .expect("the module of the tests runs");
        check(&cases);
    });
}

/// A value of the process that shows each file under `shown/`, gives each
/// raise the line `the frame`, and has kept no interrupt.
fn undoing() -> Undoing<'static> {
    Undoing {
        sync: Some("test".to_owned()),
        runs: Box::new(|function, args, kwargs| function.call(args, kwargs)),
        shown: Box::new(|file: &str| format!("shown/{file}")),
        frame: Box::new(|_: &PyErr| Some("the frame".to_owned())),
        kept: Box::new(|| false),
        calls: Box::new(|_, _| Ok(())),
        holds: Box::new(|_| ()),
        shares: Box::new(|_| Ok(Vec::new())),
    }
}

fn test<'py>(cases: &Bound<'py, PyModule>, name: &str) -> Bound<'py, PyAny> {
    cases
        .getattr(name)
        .unwrap_or_else(|_| panic!("the module of the tests holds {name}"))
}

/// The names that the methods of the stocks of `cases` wrote, in order.
fn log(cases: &Bound<'_, PyModule>) -> Vec<String> {
    cases
        .getattr("LOG")
        .and_then(|log| log.extract())
        .expect("LOG holds the names of the methods as strings")
}

/// The words of `unbuilt`, beside its variant, for a message.
fn told(unbuilt: &Unbuilt) -> String {
    match unbuilt {
        Unbuilt::Refused(words) => format!("Refused({words})"),
        Unbuilt::Raised(words, under) => format!("Raised({words}, {under:?})"),
        Unbuilt::Blocked(words) => format!("Blocked({words})"),
    }
}

/// What `inputs` gave, for a message.
fn gave(built: &Result<Inputs<'_>, Unbuilt>) -> String {
    built
        .as_ref()
        .err()
        .map_or_else(|| "its inputs".to_owned(), told)
}

#[test]
fn a_test_takes_the_value_of_a_fixture_and_of_a_stock_and_the_undo_discards_the_stock() {
    with_cases(c"used", |cases| {
        let view = undoing();
        let (built, stocks) =
            purba_fixtures::inputs(&test(cases, "test_used"), None, &[], &[], &view);
        let inputs = built.unwrap_or_else(|unbuilt| panic!("test_used builds: {}", told(&unbuilt)));
        assert_eq!(
            inputs.kwargs.to_string(),
            "{'n': 1, 'first': 'first'}",
            "test_used takes the value of one and the sample of First by name"
        );
        let undone = stocks.undo(cases.py(), true, &view);
        assert!(
            undone.errors.is_empty(),
            "the undo of First keeps no error: {:?}",
            undone.errors
        );
        assert_eq!(
            log(cases),
            ["First.sample", "First.discard"],
            "the undo discards the sample of First"
        );
    });
}

#[test]
fn a_parameter_with_no_default_refuses_its_test_and_shows_the_file_by_the_value() {
    with_cases(c"no_default", |cases| {
        let (built, _) =
            purba_fixtures::inputs(&test(cases, "test_no_default"), None, &[], &[], &undoing());
        let Err(Unbuilt::Refused(words)) = &built else {
            panic!("test_no_default is refused, and gave {}", gave(&built));
        };
        assert_eq!(
            words,
            "the parameter n of test_no_default at shown/cases.py:50 has no default, and purba \
             cannot see which fixture builds it: give n a default, `n = use(…)`, or a value",
            "the refusal names the parameter, and shows its file by the value's shown"
        );
    });
}

#[test]
fn a_fixture_that_raises_gives_the_line_of_the_values_frame_under_its_words() {
    with_cases(c"raised", |cases| {
        let (built, _) =
            purba_fixtures::inputs(&test(cases, "test_raised"), None, &[], &[], &undoing());
        let Err(Unbuilt::Raised(words, under)) = &built else {
            panic!(
                "a raise in boom stops test_raised, and it gave {}",
                gave(&built)
            );
        };
        assert_eq!(
            words, "boom raised ValueError: boom",
            "the words name the fixture and its exception"
        );
        assert_eq!(
            under.as_deref(),
            Some("the frame"),
            "the line under the words is the one that the value's frame gives"
        );
    });
}

#[test]
fn a_test_that_takes_a_stock_that_an_earlier_case_left_changed_is_blocked() {
    with_cases(c"blocked", |cases| {
        let view = undoing();
        let (built, stocks) =
            purba_fixtures::inputs(&test(cases, "test_leaky"), None, &[], &[], &view);
        if let Err(unbuilt) = &built {
            panic!("test_leaky builds: {}", told(unbuilt));
        }
        let blocked: Vec<_> = stocks
            .undo(cases.py(), true, &view)
            .changed
            .into_iter()
            .map(|changed| changed.left_by(&"test_leaky"))
            .collect();
        let (built, stocks) =
            purba_fixtures::inputs(&test(cases, "test_later"), None, &blocked, &[], &view);
        let Err(Unbuilt::Blocked(words)) = &built else {
            panic!(
                "test_later takes Leaky, which test_leaky left changed, and it gave {}",
                gave(&built)
            );
        };
        assert_eq!(
            words, "test_leaky left Leaky changed",
            "the block names the case that left Leaky changed"
        );
        let undone = stocks.undo(cases.py(), true, &view);
        assert!(
            undone.errors.is_empty() && undone.changed.is_empty(),
            "a blocked test opens no Leaky, so its undo restores none: {:?} {:?}",
            undone.errors,
            undone.changed
        );
    });
}

#[test]
fn the_undo_discards_the_stocks_in_the_reverse_order_of_their_build() {
    with_cases(c"two", |cases| {
        let view = undoing();
        let (built, stocks) =
            purba_fixtures::inputs(&test(cases, "test_two"), None, &[], &[], &view);
        if let Err(unbuilt) = &built {
            panic!("test_two builds: {}", told(unbuilt));
        }
        let undone = stocks.undo(cases.py(), true, &view);
        assert!(
            undone.errors.is_empty(),
            "the undo of First and Second keeps no error: {:?}",
            undone.errors
        );
        assert_eq!(
            log(cases),
            [
                "First.sample",
                "Second.sample",
                "Second.discard",
                "First.discard"
            ],
            "Second, built last, is discarded first"
        );
    });
}

#[test]
fn a_stock_that_restore_leaves_changed_names_the_file_of_restore_by_the_value() {
    with_cases(c"leaky", |cases| {
        let view = undoing();
        let (built, stocks) =
            purba_fixtures::inputs(&test(cases, "test_leaky"), None, &[], &[], &view);
        if let Err(unbuilt) = &built {
            panic!("test_leaky builds: {}", told(unbuilt));
        }
        let undone = stocks.undo(cases.py(), true, &view);
        assert_eq!(
            undone.errors,
            [(
                Some("stock-left-changed"),
                "Leaky after restore at shown/cases.py:41".to_owned(),
                Some("expected  []\nreading   ['left']".to_owned())
            )],
            "the line of the changed stock shows the file of restore by the value's shown"
        );
        let changed: Vec<_> = undone
            .changed
            .iter()
            .map(|changed| (changed.key.as_str(), changed.unchecked))
            .collect();
        assert_eq!(
            changed,
            [("cases.py:Leaky", false)],
            "the undo leaves Leaky changed, and checked"
        );
    });
}
