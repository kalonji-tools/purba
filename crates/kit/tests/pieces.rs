use std::ffi::CStr;
use std::sync::{Mutex, PoisonError};

use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods, PyModule, PyModuleMethods, PyType};
use pyo3::{Bound, Python};

/// The warning filters belong to the one interpreter of this binary, and each
/// test that enters a `warns` sets them, so those tests take this lock first.
static FILTERS: Mutex<()> = Mutex::new(());

/// The names that `code` binds, run by hand with the kit's pieces in reach.
fn ran<'py>(py: Python<'py>, code: &CStr) -> Bound<'py, PyDict> {
    let purba = PyModule::new(py, "purba").expect("Python makes a module");
    purba_kit::add(&purba).expect("the module takes each piece");
    let names = purba.dict().copy().expect("Python copies a dict");
    py.run(code, Some(&names), None)
        .expect("the code catches what each piece raises");
    names
}

/// The text that `names` binds to `name`.
fn text(names: &Bound<'_, PyDict>, name: &str) -> String {
    names
        .get_item(name)
        .expect("a dict reads a key")
        .unwrap_or_else(|| panic!("the code binds {name}"))
        .extract()
        .unwrap_or_else(|_| panic!("{name} is a str"))
}

/// Each way a `raises` meets its statement, by hand.
const RAISES: &CStr = c"
class Closed(Exception):
    pass

def lend(open_):
    if not open_:
        raise Closed('the library is closed')

with raises(Closed, match='closed') as caught:
    lend(False)
held = type(caught.value).__name__ + ': ' + str(caught.value)

try:
    with raises(Closed, match='closed'):
        lend(True)
except AssertionError as e:
    no_raise = str(e)

try:
    with raises(Closed, match='open'):
        lend(False)
except AssertionError as e:
    other_message = str(e)

try:
    with raises(Closed):
        lend(True)
except AssertionError as e:
    no_match = str(e)

try:
    with raises(KeyError, match='Dune'):
        lend(False)
except Closed as e:
    other_type = str(e)

with raises(LookupError, match='k') as caught:
    {}['k']
subclass = type(caught.value).__name__ + ': ' + str(caught.value)
";

#[test]
fn by_hand_a_raises_swallows_the_raise_it_expects_and_raises_assertion_error_with_its_line() {
    Python::initialize();
    Python::attach(|py| {
        let names = ran(py, RAISES);
        assert_eq!(
            text(&names, "held"),
            "Closed: the library is closed",
            "a raise that matches is swallowed, and caught.value holds the raise, of its type"
        );
        assert_eq!(
            text(&names, "no_raise"),
            "the raises at line 14 expects Closed matching 'closed', \
             and the statement did not raise it",
            "a statement that does not raise gives the line of the with"
        );
        assert_eq!(
            text(&names, "other_message"),
            "the raises at line 20 expects Closed matching 'open', \
             and it raised 'the library is closed'",
            "a raise whose message does not match names what it raised"
        );
        assert_eq!(
            text(&names, "no_match"),
            "the raises at line 26 expects Closed, and the statement did not raise it",
            "a raises with no match= names the type alone"
        );
        assert_eq!(
            text(&names, "other_type"),
            "the library is closed",
            "a raise of another type goes on, as after a try of one path"
        );
        assert_eq!(
            text(&names, "subclass"),
            "KeyError: 'k'",
            "a raises catches a raise of a subclass of its type"
        );
    });
}

/// Each way a `warns` meets its statement, by hand, under Python's default
/// warning filters.
const WARNS: &CStr = c"
import warnings

def retire():
    warnings.warn('old', DeprecationWarning, stacklevel=2)

def shout():
    warnings.warn('loud', UserWarning)
    warnings.warn('old', DeprecationWarning)

filters = getattr(warnings, '_get_filters', lambda: warnings.filters)
before = list(filters())
with warns(DeprecationWarning, match='^old$') as caught:
    retire()
held = type(caught.value).__name__ + ': ' + str(caught.value)
same_filters = list(filters()) == before

with warnings.catch_warnings(record=True) as outer:
    warnings.simplefilter('always')
    with warns(DeprecationWarning, match='old'):
        shout()
went_on = [(w.category.__name__, str(w.message)) for w in outer]

try:
    with warns(DeprecationWarning, match='^old$'):
        pass
except AssertionError as e:
    no_warning = str(e)

try:
    with warns(DeprecationWarning, match='^old$'):
        warnings.warn('older', DeprecationWarning)
except AssertionError as e:
    other_message = str(e)

def several():
    warnings.warn('old one', DeprecationWarning)
    warnings.warn('gone', DeprecationWarning)
    warnings.warn('old two', DeprecationWarning)

with warnings.catch_warnings(record=True) as outer:
    warnings.simplefilter('always')
    with warns(DeprecationWarning, match='^old') as caught:
        several()
first = str(caught.value)
went_on_of_kind = [(w.category.__name__, str(w.message)) for w in outer]

with warns(Warning, match='^old$') as caught:
    retire()
subclass = type(caught.value).__name__ + ': ' + str(caught.value)

def twice():
    warnings.warn('loud', UserWarning)
    warnings.warn('louder', UserWarning)

try:
    with warns(UserWarning, match='^quiet$'):
        twice()
except AssertionError as e:
    two_said = str(e)
same_after_failure = list(filters()) == before
";

#[test]
fn by_hand_a_warns_shows_every_category_puts_the_filters_back_and_passes_on_the_rest() {
    let _filters = FILTERS.lock().unwrap_or_else(PoisonError::into_inner);
    Python::initialize();
    Python::attach(|py| {
        let names = ran(py, WARNS);
        assert_eq!(
            text(&names, "held"),
            "DeprecationWarning: old",
            "a DeprecationWarning shows inside warns though the default filters drop it, \
             and caught.value holds the warning"
        );
        assert!(
            names
                .get_item("same_filters")
                .expect("a dict reads a key")
                .expect("the code binds same_filters")
                .is_truthy()
                .expect("a bool has a truth"),
            "the warning filters after the block are those before it, read through \
             warnings._get_filters where it exists, which also shows a filter that a \
             catch_warnings keeps in a context variable"
        );
        let went_on: Vec<(String, String)> = names
            .get_item("went_on")
            .expect("a dict reads a key")
            .expect("the code binds went_on")
            .extract()
            .expect("went_on is a list of pairs of str");
        assert_eq!(
            went_on,
            [("UserWarning".to_owned(), "loud".to_owned())],
            "a warning that does not match goes on as it came, and the one that matched does not"
        );
        assert_eq!(
            text(&names, "no_warning"),
            "the warns at line 25 expects DeprecationWarning matching '^old$', \
             and the statement did not warn it",
            "a statement that does not warn gives the line of the with"
        );
        assert_eq!(
            text(&names, "other_message"),
            "the warns at line 31 expects DeprecationWarning matching '^old$', \
             and it warned 'older'",
            "a warning whose message does not match names what it warned"
        );
        let went_on_of_kind: Vec<(String, String)> = names
            .get_item("went_on_of_kind")
            .expect("a dict reads a key")
            .expect("the code binds went_on_of_kind")
            .extract()
            .expect("went_on_of_kind is a list of pairs of str");
        assert_eq!(
            (text(&names, "first"), went_on_of_kind),
            (
                "old one".to_owned(),
                vec![("DeprecationWarning".to_owned(), "gone".to_owned())]
            ),
            "of two warnings that match, caught.value holds the first and neither goes on; a \
             warning of the same category that does not match goes on"
        );
        assert_eq!(
            text(&names, "subclass"),
            "DeprecationWarning: old",
            "a warns catches a warning of a subclass of its category"
        );
        assert_eq!(
            text(&names, "two_said"),
            "the warns at line 57 expects UserWarning matching '^quiet$', \
             and it warned 'loud', 'louder'",
            "a warns that fails names each warning of its category that it saw"
        );
        assert!(
            names
                .get_item("same_after_failure")
                .expect("a dict reads a key")
                .expect("the code binds same_after_failure")
                .is_truthy()
                .expect("a bool has a truth"),
            "after each warns of the module, also each one that failed, the warning filters are \
             those that the module began with"
        );
    });
}

/// A module of a library that warns. Its name differs from the name of its
/// file, and no file at its path holds its source, as no loader gives the
/// source of a test module that purba loads.
const LENDING: &CStr = c"
import warnings

def leak(thing):
    warnings.warn('old', DeprecationWarning)
    warnings.warn('open', ResourceWarning, source=thing)

def shout():
    warnings.warn('old', DeprecationWarning)
    warnings.warn('loud', UserWarning)

def say():
    warnings.warn('loud', UserWarning)

def repeat():
    warnings.warn('old', DeprecationWarning)
    say()
    say()
";

/// Each warning of `lending` that goes on through a `warns`, under the filters
/// of the run, beside the same warning with no `warns`.
const SENT_ON: &CStr = c"
import warnings

with warnings.catch_warnings(record=True) as outer:
    warnings.simplefilter('always')
    warnings.filterwarnings('ignore', category=UserWarning, module='library.lending')
    lending.say()
    with warns(DeprecationWarning, match='^old$'):
        lending.shout()
filtered = [str(w.message) for w in outer]

with warnings.catch_warnings(record=True) as outer:
    warnings.simplefilter('default')
    lending.say()
    lending.say()
plain = [str(w.message) for w in outer]

with warnings.catch_warnings(record=True) as outer:
    warnings.simplefilter('default')
    with warns(DeprecationWarning, match='^old$'):
        lending.repeat()
    lending.say()
sent_on = [str(w.message) for w in outer]

thing = object()
with warnings.catch_warnings(record=True) as outer:
    warnings.simplefilter('always')
    with warns(DeprecationWarning, match='^old$'):
        lending.leak(thing)
kept_source = [w.source is thing for w in outer]
";

#[test]
fn by_hand_a_warns_sends_each_other_warning_on_with_its_module_and_its_registry() {
    let _filters = FILTERS.lock().unwrap_or_else(PoisonError::into_inner);
    Python::initialize();
    Python::attach(|py| {
        let purba = PyModule::new(py, "purba").expect("Python makes a module");
        purba_kit::add(&purba).expect("the module takes each piece");
        let names = purba.dict().copy().expect("Python copies a dict");
        let lending = PyModule::from_code(py, LENDING, c"/library/lending.py", c"library.lending")
            .expect("Python loads a module from code");
        names
            .set_item("lending", lending)
            .expect("a dict takes a key");
        py.run(SENT_ON, Some(&names), None)
            .expect("the code runs each warns");
        let messages = |name: &str| -> Vec<String> {
            names
                .get_item(name)
                .expect("a dict reads a key")
                .unwrap_or_else(|| panic!("the code binds {name}"))
                .extract()
                .unwrap_or_else(|_| panic!("{name} is a list of str"))
        };
        let kept_source: Vec<bool> = names
            .get_item("kept_source")
            .expect("a dict reads a key")
            .expect("the code binds kept_source")
            .extract()
            .expect("kept_source is a list of bool");
        assert_eq!(
            (
                messages("filtered"),
                messages("plain"),
                messages("sent_on"),
                kept_source
            ),
            (
                Vec::new(),
                vec!["loud".to_owned()],
                vec!["loud".to_owned()],
                vec![true]
            ),
            "a filter that names the module of a warning, and not its file, hides it, also when a \
             warns sends it on; the action default shows a warning that one line gives twice once, \
             with no warns, and when a warns sends it on, as the registry of its module counts it, \
             also for the same warning after the warns; a warning that a warns sends on keeps its \
             source"
        );
    });
}

/// A misuse of each piece, by hand.
const MISUSED: &CStr = c"
try:
    raises((KeyError, ValueError), match='x')
except TypeError as e:
    raises_tuple = str(e)

try:
    warns((UserWarning, DeprecationWarning), match='x')
except TypeError as e:
    warns_tuple = str(e)

try:
    raises(KeyError, 'x')
except TypeError as e:
    by_position = str(e)

try:
    warns(UserWarning, 'x')
except TypeError as e:
    warns_by_position = str(e)

try:
    raises(KeyError, match='x').__enter__().value
except LookupError as e:
    empty = str(e)
";

#[test]
fn by_hand_a_piece_takes_one_type_and_match_by_keyword_and_holds_nothing_before_a_catch() {
    Python::initialize();
    Python::attach(|py| {
        let names = ran(py, MISUSED);
        assert_eq!(
            text(&names, "raises_tuple"),
            "the type of raises is a tuple, not a type",
            "a raises takes one type, in the words of skip_if's TypeError"
        );
        assert_eq!(
            text(&names, "warns_tuple"),
            "the type of warns is a tuple, not a type",
            "a warns takes one type"
        );
        assert!(
            ["by_position", "warns_by_position"]
                .iter()
                .all(|name| names.get_item(name).expect("a dict reads a key").is_some()),
            "match= by position is a TypeError, in a raises and in a warns"
        );
        assert_eq!(
            text(&names, "empty"),
            "nothing was caught",
            "caught.value raises while the piece holds nothing"
        );
    });
}

/// The class of each piece, and a class that only copies the attribute that
/// the pieces once carried.
const CLASSES: &CStr = c"
class Forged:
    __purba_piece__ = 'raises'

raises_class = type(raises(ValueError))
warns_class = type(warns(UserWarning))
";

#[test]
fn the_kit_names_the_piece_of_each_of_its_classes_and_of_no_other_class() {
    Python::initialize();
    Python::attach(|py| {
        let names = ran(py, CLASSES);
        let piece = |name: &str| {
            let class = names
                .get_item(name)
                .expect("a dict reads a key")
                .unwrap_or_else(|| panic!("the code binds {name}"));
            purba_kit::piece(class.cast::<PyType>().expect("each name is a class"))
        };
        assert_eq!(
            [piece("raises_class"), piece("warns_class"), piece("Forged")],
            [Some("raises"), Some("warns"), None],
            "the class of raises and of warns each name their piece, and a class that only \
             copies the attribute names none"
        );
    });
}

/// What an `approx` does by hand: each row is a comparison or a call, and the
/// text of what it gives or raises.
const APPROX: &CStr = c"
from decimal import Decimal
from fractions import Fraction

inf, nan = float('inf'), float('nan')

def said(make):
    try:
        return repr(make())
    except Exception as e:
        return type(e).__name__ + ': ' + str(e)

rows = '\\n'.join(said(make) for make in (
    lambda: approx(0.3, abs=1e-9),
    lambda: approx(0.7, rel=1e-6),
    lambda: 0.1 + 0.2 == approx(0.3, abs=1e-9),
    lambda: 0.3 == approx(0.3, abs=0),
    lambda: 0.1 + 0.2 == approx(0.3, abs=0),
    lambda: 2.0 == approx(1.0, abs=1),
    lambda: 2.0 == approx(1.0, rel=0.5),
    lambda: 1.5 == approx(1.0, rel=0.5),
    lambda: -0.3 == approx(-0.3000001, rel=1e-3),
    lambda: Fraction(3, 10) == approx(0.3, abs=1e-9),
    lambda: 0.3 + 1j == approx(0.3 + 1j, abs=1e-9),
    lambda: Decimal('3.0') == approx(3, abs=1e-9),
    lambda: Decimal('3.0') == approx(3.0, abs=1e-9),
    lambda: True == approx(1.0, abs=1e-9),
    lambda: nan == approx(0.3, abs=1e-9),
    lambda: Decimal('nan') == approx(3, abs=1e-9),
    lambda: nan == approx(nan, abs=1e-9),
    lambda: inf == approx(inf, rel=1e-9),
    lambda: inf == approx(inf, abs=1e-9),
    lambda: 1.0 == approx(inf, rel=1e-9),
    lambda: -inf == approx(inf, rel=1e-9),
    lambda: inf == approx(0.3, abs=1e-9),
    lambda: inf == approx(0.3, abs=inf),
    lambda: inf == approx(1e300, rel=1e10),
    lambda: 10**400 == approx(10**400, abs=1),
    lambda: 10**400 == approx(1, abs=1),
    lambda: 10**400 == approx(1.0, abs=1),
    lambda: 'a' == approx(0.3, abs=1e-9),
    lambda: [0.1 + 0.2] == [approx(0.3, abs=1e-9)],
    lambda: 0.4 != approx(0.3, abs=1e-9),
    lambda: approx(0.3),
    lambda: approx(0.3, abs=1e-9, rel=1e-9),
    lambda: approx(0.3, abs=1 - 2),
    lambda: approx(0.3, rel=nan),
    lambda: approx('a' * 3, abs=1),
    lambda: approx([0.3], abs=1),
    lambda: approx(True, abs=1),
    lambda: {approx(0.3, abs=1e-9)},
))
hashed = rows.rpartition('\\n')[2].partition(':')[0]
rows = rows.rpartition('\\n')[0]
";

#[test]
fn by_hand_an_approx_is_a_plain_object_that_equals_what_lies_within_its_tolerance() {
    Python::initialize();
    Python::attach(|py| {
        let names = ran(py, APPROX);
        assert_eq!(
            text(&names, "rows").lines().collect::<Vec<_>>(),
            [
                "0.3 ± 1.0e-09",
                "0.7 ± 7.0e-07",
                "True",
                "True",
                "False",
                "True",
                "False",
                "True",
                "True",
                "True",
                "True",
                "True",
                "False",
                "False",
                "False",
                "False",
                "False",
                "True",
                "True",
                "False",
                "False",
                "False",
                "False",
                "False",
                "True",
                "False",
                "OverflowError: int too large to convert to float",
                "False",
                "True",
                "TypeError: only == takes an approx",
                "TypeError: an approx takes one tolerance, abs= or rel=",
                "TypeError: an approx takes one tolerance, abs= or rel=",
                "ValueError: the tolerance of an approx is 0 or more",
                "ValueError: the tolerance of an approx is 0 or more",
                "TypeError: an approx takes one number, and got a str",
                "TypeError: an approx takes one number, and got a list",
                "TypeError: an approx takes one number, and got a bool",
            ],
            "a gap equal to the tolerance holds, rel= is a share of the expected number, an \
             infinity equals only itself, and nan, a bool, a str and a Decimal beside a float \
             equal no approx; an int too large for a float raises beside one, != raises, and so \
             does a call with no tolerance, two, one below 0 or nan, or a value that is no number"
        );
        assert_eq!(
            text(&names, "hashed"),
            "TypeError",
            "no set and no dict finds an approx by its value"
        );
    });
}
