//! The judge of a reading: whether it held, and the words of a failure.

use purba_errors::Shown;
use purba_kit::{Approx, article, own, plain, said};
use purba_parsing::Reads;
use pyo3::basic::CompareOp;
use pyo3::types::{
    PyAnyMethods, PyBool, PyDict, PyDictMethods, PyList, PyTuple, PyTupleMethods, PyTypeMethods,
};
use pyo3::{Bound, IntoPyObject, PyAny, PyResult};
use ruff_python_ast::CmpOp;

use crate::rewrite::{Check, Items, reading_side};

/// Whether `left` and `right` hold by `op`, as Python's own operator decides.
fn holds(op: CmpOp, left: &Bound<'_, PyAny>, right: &Bound<'_, PyAny>) -> PyResult<bool> {
    let by = |op| left.rich_compare(right, op)?.is_truthy();
    match op {
        CmpOp::Eq => by(CompareOp::Eq),
        CmpOp::NotEq => by(CompareOp::Ne),
        CmpOp::Lt => by(CompareOp::Lt),
        CmpOp::LtE => by(CompareOp::Le),
        CmpOp::Gt => by(CompareOp::Gt),
        CmpOp::GtE => by(CompareOp::Ge),
        CmpOp::In => right.contains(left),
        CmpOp::NotIn => right.contains(left).map(|contains| !contains),
        CmpOp::Is => Ok(left.is(right)),
        CmpOp::IsNot => Ok(!left.is(right)),
    }
}

/// The steps down to an item: the index or the key of each.
type Path<'py> = Vec<Bound<'py, PyAny>>;

/// Where a bool met a value that is not a bool: the steps down to the two
/// items, then the expected item and the item of the reading.
type Met<'py> = (Path<'py>, Bound<'py, PyAny>, Bound<'py, PyAny>);

/// The first item of `expected` that `look` gives something for beside the item
/// of `reading` at its place, at any depth of a list, a tuple or a dict: the
/// steps down to it, and what `look` gave. It reads a dict by the keys of
/// `expected`.
fn first_item<'py, T>(
    expected: &Bound<'py, PyAny>,
    reading: &Bound<'py, PyAny>,
    look: &impl Fn(&Bound<'py, PyAny>, &Bound<'py, PyAny>) -> PyResult<Option<T>>,
) -> PyResult<Option<(Path<'py>, T)>> {
    if let Some(found) = look(expected, reading)? {
        return Ok(Some((Vec::new(), found)));
    }
    let deeper = |step: Bound<'py, PyAny>,
                  expected: Bound<'py, PyAny>,
                  reading: Bound<'py, PyAny>|
     -> PyResult<Option<(Path<'py>, T)>> {
        Ok(
            first_item(&expected, &reading, look)?.map(|(mut path, found)| {
                path.insert(0, step);
                (path, found)
            }),
        )
    };
    if let (Ok(expected), Ok(reading)) = (expected.cast::<PyDict>(), reading.cast::<PyDict>()) {
        for (key, item) in expected.iter() {
            if let Some(other) = reading.get_item(&key)?
                && let Some(found) = deeper(key, item, other)?
            {
                return Ok(Some(found));
            }
        }
        return Ok(None);
    }
    let is_sequence = |value: &Bound<'py, PyAny>| {
        value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>()
    };
    if is_sequence(expected) && is_sequence(reading) {
        for index in 0..expected.len()?.min(reading.len()?) {
            let step = index.into_pyobject(expected.py())?.into_any();
            let (item, other) = (expected.get_item(index)?, reading.get_item(index)?);
            if let Some(found) = deeper(step, item, other)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}

/// Where a bool meets a value that is not a bool in `expected` and `reading`:
/// the first such item, at any depth. It takes no `repr`, so that a reader ends
/// with its verdict before any.
fn bool_met<'py>(
    expected: &Bound<'py, PyAny>,
    reading: &Bound<'py, PyAny>,
) -> PyResult<Option<Met<'py>>> {
    let is_bool = |value: &Bound<'py, PyAny>| value.is_instance_of::<PyBool>();
    let met = first_item(expected, reading, &|expected, reading| {
        Ok((is_bool(expected) != is_bool(reading)).then(|| (expected.clone(), reading.clone())))
    })?;
    Ok(met.map(|(path, (expected, reading))| (path, expected, reading)))
}

/// The words of the first item of `reading` that an `approx` of `expected` does
/// not equal, after the steps down to it. `None` when each `approx` equals its
/// item, or when the code of an item raised as Python compared the two.
fn too_far(expected: &Bound<'_, PyAny>, reading: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
    let look = |expected: &Bound<'_, PyAny>, reading: &Bound<'_, PyAny>| {
        expected
            .cast::<Approx>()
            .map_or(Ok(None), |approx| approx.get().apart(reading))
    };
    match own(expected.py(), first_item(expected, reading, &look))? {
        Ok(Some((path, words))) => at(&path, &words).map(Some),
        Ok(None) | Err(_) => Ok(None),
    }
}

/// Whether `value` and `right` hold by `op`, as Python's own operator decides,
/// but an `==` fails where a bool meets a value that is not a bool, and gives
/// where. `expected_left` says whether `value` is the expected value.
fn compared<'py>(
    op: CmpOp,
    expected_left: bool,
    value: &Bound<'py, PyAny>,
    right: &Bound<'py, PyAny>,
) -> PyResult<(bool, Option<Met<'py>>)> {
    if !holds(op, value, right)? {
        return Ok((false, None));
    }
    if op != CmpOp::Eq {
        return Ok((true, None));
    }
    let (expected, reading) = if expected_left {
        (value, right)
    } else {
        (right, value)
    };
    Ok(bool_met(expected, reading)?.map_or((true, None), |met| (false, Some(met))))
}

/// Whether `value`, and `other` when the expectation hands one, hold by
/// `check`, as Python decides, but an `==` fails where a bool meets a value
/// that is not a bool, and gives where. With no check, `value` holds when it is
/// true. It is `None` when the values do not match the check. Then no check or
/// `not` gets two values, a check of two values gets one, or the check is of an
/// `all()` or an `any()`.
fn held<'py>(
    check: Option<&Check>,
    value: &Bound<'py, PyAny>,
    other: Option<&Bound<'py, PyAny>>,
) -> PyResult<Option<(bool, Option<Met<'py>>)>> {
    let call = |method: &str, argument: &Bound<'_, PyAny>| {
        value.call_method1(method, (argument,))?.is_truthy()
    };
    match (check, other) {
        (None, None) => value.is_truthy(),
        (Some(Check::Compare { op, expected_left }), Some(right)) => {
            return compared(*op, *expected_left, value, right).map(Some);
        }
        (Some(Check::Read { read, .. }), other) => match (read, other) {
            (Reads::Not, None) => value.is_truthy().map(|truthy| !truthy),
            (Reads::Instance, Some(kind)) => value.is_instance(kind),
            (Reads::Start, Some(argument)) => call("startswith", argument),
            (Reads::End, Some(argument)) => call("endswith", argument),
            (Reads::Not, Some(_)) | (Reads::Instance | Reads::Start | Reads::End, None) => {
                return Ok(None);
            }
        },
        (None, Some(_)) | (Some(Check::Compare { .. }), None) | (Some(Check::Each(_)), _) => {
            return Ok(None);
        }
    }
    .map(|holds| Some((holds, None)))
}

/// The `repr` of `value`, or the words of its raise.
///
/// # Errors
///
/// A raise that belongs to the test, as [`own`] says. Each function below that
/// takes a `repr` gives the same.
fn repr_of(value: &Bound<'_, PyAny>) -> PyResult<Result<String, String>> {
    let py = value.py();
    Ok(match own(py, value.repr())? {
        Ok(text) => Ok(plain(&text)),
        Err(err) => Err(format!("(repr raised {})", said(py, &err)?)),
    })
}

/// The text of [`repr_of`], whichever it gives.
fn text_of(value: &Bound<'_, PyAny>) -> PyResult<String> {
    repr_of(value).map(|text| text.unwrap_or_else(|words| words))
}

/// The name of the class of `value`.
pub fn class_of(value: &Bound<'_, PyAny>) -> String {
    value.get_type().name().map_or_default(|name| plain(&name))
}

/// The type of an `isinstance` that holds an input, as its failed line names
/// it: a class by its `__qualname__`, a tuple by its items, and any other
/// value, such as a union, by `str()`.
fn class_text(kind: &Bound<'_, PyAny>) -> PyResult<String> {
    if let Ok(tuple) = kind.cast::<PyTuple>() {
        let items: PyResult<Vec<String>> = tuple.iter().map(|item| class_text(&item)).collect();
        return Ok(format!("({})", items?.join(", ")));
    }
    let py = kind.py();
    let name = own(py, kind.getattr("__qualname__"))?.and_then(|name| name.extract());
    if let Ok(name) = name {
        return Ok(name);
    }
    Ok(own(py, kind.str())?.map_or_default(|text| plain(&text)))
}

/// The words of where a bool met a value that is not a bool: the `repr` of the
/// index or the key of each step, then the class of the item of the reading,
/// then the class of the expected item.
fn why((path, expected, reading): &Met<'_>) -> PyResult<String> {
    let words = format!(
        "{} is not {}",
        article(&class_of(reading)),
        article(&class_of(expected))
    );
    at(path, &words)
}

/// `words` after the `repr` of the index or the key of each step of `path`.
fn at(path: &[Bound<'_, PyAny>], words: &str) -> PyResult<String> {
    if path.is_empty() {
        return Ok(words.to_owned());
    }
    let mut steps = String::new();
    for step in path {
        steps.push('[');
        steps.push_str(&text_of(step)?);
        steps.push(']');
    }
    Ok(format!("{steps}: {words}"))
}

/// What an expectation that checks `value`, and `other` when it hands one, by
/// `check` shows. `met` is where a bool met a value that is not a bool, when
/// that failed an `==` that Python holds.
fn shown(
    check: &Check,
    value: &Bound<'_, PyAny>,
    other: Option<&Bound<'_, PyAny>>,
    met: Option<&Met<'_>>,
) -> PyResult<Option<Shown>> {
    let (op, expected_left, right) = match (check, other) {
        (Check::Compare { op, expected_left }, Some(right)) => (*op, *expected_left, right),
        (Check::Read { read, kind }, other) => {
            let argument = || other.map_or_else(|| Ok(String::new()), text_of);
            let reading = text_of(value)?;
            let (expected, reading) = match read {
                Reads::Not => ("empty or false".to_owned(), reading),
                Reads::Instance => (
                    format!(
                        "an instance of {}",
                        if kind.is_empty() {
                            other.map_or_else(|| Ok(String::new()), class_text)?
                        } else {
                            kind.clone()
                        }
                    ),
                    format!("{reading} ({})", class_of(value)),
                ),
                Reads::Start => (format!("to start with {}", argument()?), reading),
                Reads::End => (format!("to end with {}", argument()?), reading),
            };
            return Ok(Some(Shown::Values {
                expected,
                reading,
                why: None,
            }));
        }
        (Check::Compare { .. }, None) | (Check::Each(_), _) => return Ok(None),
    };
    let (expected, reading) = if expected_left {
        (value, right)
    } else {
        (right, value)
    };
    let (mut expected_text, mut reading_text) = (repr_of(expected)?, repr_of(reading)?);
    if let (Ok(expected_text), Ok(reading_text)) = (&mut expected_text, &mut reading_text)
        && expected_text == reading_text
    {
        for (text, value) in [(expected_text, expected), (reading_text, reading)] {
            text.push_str(" (");
            text.push_str(&class_of(value));
            text.push(')');
        }
    }
    Ok(Some(Shown::Values {
        expected: rule(op, expected_left, expected_text.unwrap_or_else(|text| text)),
        reading: reading_text.unwrap_or_else(|text| text),
        why: match met {
            Some(met) => Some(why(met)?),
            None if op == CmpOp::Eq => too_far(expected, reading)?,
            None => None,
        },
    }))
}

/// One item of an `all()` or an `any()`: its index, whether it holds the
/// check, the item, and the value of the side that the check reads.
type Row<'py> = (usize, bool, Bound<'py, PyAny>, Bound<'py, PyAny>);

/// Whether the `all()` or the `any()` of `items` holds over `reading`, the row
/// of each item that a failure names, and how many items it read. `make` gives
/// each item of `reading` with the parts of its check. An `any()` stops at its
/// first item that holds, and an `all()` at its first item that breaks, as
/// Python's own do. An `any()` of no item fails, and an `all()` of no item
/// holds. It takes no `repr`, so a reader ends with its verdict before any.
/// It gives `None` when the parts of an item do not match the check of an item.
fn read_each<'py>(
    items: &Items,
    reading: &Bound<'py, PyAny>,
    make: &Bound<'py, PyAny>,
) -> PyResult<Option<(bool, Vec<Row<'py>>, usize)>> {
    let row_of = |index: usize, row: Bound<'py, PyAny>| -> PyResult<Option<Row<'py>>> {
        let (first, second) = match row.len()? {
            2 => (row.get_item(1)?, None),
            3 => (row.get_item(1)?, Some(row.get_item(2)?)),
            _ => return Ok(None),
        };
        let Some((holds, _)) = held(Some(&items.item), &first, second.as_ref())? else {
            return Ok(None);
        };
        let value = reading_side(&items.item, first, second);
        Ok(Some((index, holds, row.get_item(0)?, value)))
    };
    let mut rows: Vec<Row<'py>> = Vec::new();
    let mut read = 0;
    for (index, row) in make.call1((reading,))?.try_iter()?.enumerate() {
        let Some(row) = row_of(index, row?)? else {
            return Ok(None);
        };
        read += 1;
        let holds = row.1;
        if items.any || !holds {
            rows.push(row);
        }
        if items.any == holds {
            break;
        }
    }
    // Each reading stops at the row that decides it, so the last row gives the
    // verdict, and a reading of no row gives Python's verdict of no item.
    let held = rows.last().map_or(!items.any, |row| row.1);
    Ok(Some((held, rows, read)))
}

/// What a failed `all()` or `any()` of `items` shows from its `rows`, after it
/// read `total` items: a heading, then a line for the first item that breaks
/// the check of an `all()`, or for each item of an `any()`.
fn shown_items(items: &Items, rows: &[Row<'_>], total: usize) -> PyResult<Shown> {
    let heading = if items.any {
        let noun = if total == 1 { "item" } else { "items" };
        format!("none of {total} {noun} holds  {}", items.label)
    } else {
        format!("the first item that breaks  {}", items.label)
    };
    let lines = rows
        .iter()
        .map(|(index, _, item, value)| {
            let item = text_of(item)?;
            Ok(if items.bare {
                format!("[{index}]  {item}")
            } else {
                format!(
                    "[{index}]  {}  {}     {}  {item}",
                    items.side,
                    text_of(value)?,
                    items.target
                )
            })
        })
        .collect::<PyResult<_>>()?;
    Ok(Shown::Items {
        heading,
        items: lines,
    })
}

/// What the words of a failed reading need: the check of one value, or of
/// two, with the values and where a bool met a value that is not a bool; or
/// the check of each item of an `all()` or an `any()`, with the row of each
/// item that a failure names, and how many items it read.
enum Words<'a, 'py> {
    Values {
        check: Option<&'a Check>,
        value: &'a Bound<'py, PyAny>,
        other: Option<&'a Bound<'py, PyAny>>,
        met: Option<Met<'py>>,
    },
    Items {
        items: &'a Items,
        rows: Vec<Row<'py>>,
        read: usize,
    },
}

/// A reading that purba judged: whether it held, and what its words need.
pub struct Judged<'a, 'py> {
    pub(crate) held: bool,
    words: Words<'a, 'py>,
}

impl Judged<'_, '_> {
    /// What the reading shows when it fails. An expectation of no check shows
    /// nothing.
    ///
    /// # Errors
    ///
    /// A raise that belongs to the test, as [`own`] says.
    pub(crate) fn shown(&self) -> PyResult<Option<Shown>> {
        match &self.words {
            Words::Values { check: None, .. } => Ok(None),
            Words::Values {
                check: Some(check),
                value,
                other,
                met,
            } => shown(check, value, *other, met.as_ref()),
            Words::Items { items, rows, read } => shown_items(items, rows, *read).map(Some),
        }
    }

    /// The `repr` of the value of a check of one value or of two, as the row
    /// `reading` of a failure shows it. `None` for any other expectation, and
    /// when a raise that belongs to the test kept it away.
    #[must_use]
    pub fn reading(&self) -> Option<String> {
        match self.shown() {
            Ok(Some(Shown::Values { reading, .. })) => Some(reading),
            _ => None,
        }
    }

    /// The words of the fault of an `all()` that read no item.
    pub(crate) fn no_item(&self) -> Option<&str> {
        match &self.words {
            Words::Items { items, read: 0, .. } if !items.any => Some(&items.empty),
            _ => None,
        }
    }
}

/// Judges `value`, and `other` when the expectation hands one, by `check`: an
/// `all()` or an `any()` by [`read_each`], and each other check by [`held`]. It
/// takes no `repr`. It gives `None` when the values do not match the check.
pub fn judge<'a, 'py>(
    check: Option<&'a Check>,
    value: &'a Bound<'py, PyAny>,
    other: Option<&'a Bound<'py, PyAny>>,
) -> PyResult<Option<Judged<'a, 'py>>> {
    if let (Some(Check::Each(items)), Some(make)) = (check, other) {
        return Ok(
            read_each(items, value, make)?.map(|(held, rows, read)| Judged {
                held,
                words: Words::Items { items, rows, read },
            }),
        );
    }
    Ok(held(check, value, other)?.map(|(held, met)| Judged {
        held,
        words: Words::Values {
            check,
            value,
            other,
            met,
        },
    }))
}

/// The text of `expected` under the rule of `op`, read from the side of the
/// reading, where `expected_left` says whether the expected value is the left
/// side: `== 2` shows `2`, `< 2` shows `< 2`, `2 < x` shows `> 2`, and
/// `'z' in x` shows `to contain 'z'`.
fn rule(op: CmpOp, expected_left: bool, expected: String) -> String {
    let words = match (op, expected_left) {
        (CmpOp::Eq, _) => return expected,
        (CmpOp::NotEq, _) => "!=",
        (CmpOp::Lt, false) | (CmpOp::Gt, true) => "<",
        (CmpOp::LtE, false) | (CmpOp::GtE, true) => "<=",
        (CmpOp::Gt, false) | (CmpOp::Lt, true) => ">",
        (CmpOp::GtE, false) | (CmpOp::LtE, true) => ">=",
        (CmpOp::In, false) => "in",
        (CmpOp::NotIn, false) => "not in",
        (CmpOp::In, true) => "to contain",
        (CmpOp::NotIn, true) => "not to contain",
        (CmpOp::Is, _) => "is",
        (CmpOp::IsNot, _) => "is not",
    };
    format!("{words} {expected}")
}
