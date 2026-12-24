//! The judge of a reading: whether it held, and the words of a failure.

use purba_errors::Shown;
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

/// Where a bool met a value that is not a bool: the index or the key of each
/// step down to the two items, then the expected item and the item of the
/// reading.
type Met<'py> = (Vec<Bound<'py, PyAny>>, Bound<'py, PyAny>, Bound<'py, PyAny>);

/// Where a bool meets a value that is not a bool in `expected` and `reading`:
/// the first such item, at any depth of a list, a tuple or a dict. It reads a
/// dict by the keys of `expected`. It takes no `repr`, so that a reader ends
/// with its verdict before any.
fn bool_met<'py>(
    expected: &Bound<'py, PyAny>,
    reading: &Bound<'py, PyAny>,
) -> PyResult<Option<Met<'py>>> {
    let is_bool = |value: &Bound<'py, PyAny>| value.is_instance_of::<PyBool>();
    if is_bool(expected) != is_bool(reading) {
        return Ok(Some((Vec::new(), expected.clone(), reading.clone())));
    }
    let deeper = |step: Bound<'py, PyAny>,
                  expected: Bound<'py, PyAny>,
                  reading: Bound<'py, PyAny>|
     -> PyResult<Option<Met<'py>>> {
        Ok(
            bool_met(&expected, &reading)?.map(|(mut path, expected, reading)| {
                path.insert(0, step);
                (path, expected, reading)
            }),
        )
    };
    if let (Ok(expected), Ok(reading)) = (expected.cast::<PyDict>(), reading.cast::<PyDict>()) {
        for (key, item) in expected.iter() {
            if let Some(other) = reading.get_item(&key)?
                && let Some(met) = deeper(key, item, other)?
            {
                return Ok(Some(met));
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
            if let Some(met) = deeper(step, item, other)? {
                return Ok(Some(met));
            }
        }
    }
    Ok(None)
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
fn text_of(value: &Bound<'_, PyAny>) -> Result<String, String> {
    value
        .repr()
        .map(|text| text.to_string())
        .map_err(|err| format!("(repr raised {err})"))
}

/// The name of the class of `value`.
pub fn class_of(value: &Bound<'_, PyAny>) -> String {
    value
        .get_type()
        .name()
        .map_or_default(|name| name.to_string())
}

/// The type of an `isinstance` that holds an input, as its failed line names
/// it: a class by its `__qualname__`, a tuple by its items, and any other
/// value, such as a union, by `str()`.
fn class_text(kind: &Bound<'_, PyAny>) -> String {
    if let Ok(tuple) = kind.cast::<PyTuple>() {
        let items: Vec<String> = tuple.iter().map(|item| class_text(&item)).collect();
        return format!("({})", items.join(", "));
    }
    kind.getattr("__qualname__")
        .and_then(|name| name.extract::<String>())
        .or_else(|_| kind.str().map(|text| text.to_string()))
        .unwrap_or_default()
}

/// `name` after its article: `an int`, `a bool`.
pub fn article(name: &str) -> String {
    let an = name.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']);
    format!("{} {name}", if an { "an" } else { "a" })
}

/// The words of where a bool met a value that is not a bool: the `repr` of the
/// index or the key of each step, then the class of the item of the reading,
/// then the class of the expected item.
fn why((path, expected, reading): &Met<'_>) -> String {
    let words = format!(
        "{} is not {}",
        article(&class_of(reading)),
        article(&class_of(expected))
    );
    if path.is_empty() {
        return words;
    }
    let mut at = String::new();
    for step in path {
        at.push('[');
        at.push_str(&text_of(step).unwrap_or_else(|text| text));
        at.push(']');
    }
    format!("{at}: {words}")
}

/// What an expectation that checks `value`, and `other` when it hands one, by
/// `check` shows. `met` is where a bool met a value that is not a bool, when
/// that failed an `==` that Python holds.
fn shown(
    check: &Check,
    value: &Bound<'_, PyAny>,
    other: Option<&Bound<'_, PyAny>>,
    met: Option<&Met<'_>>,
) -> Option<Shown> {
    let (op, expected_left, right) = match (check, other) {
        (Check::Compare { op, expected_left }, Some(right)) => (*op, *expected_left, right),
        (Check::Read { read, kind }, other) => {
            let argument = || {
                other.map_or_else(String::new, |other| {
                    text_of(other).unwrap_or_else(|text| text)
                })
            };
            let reading = text_of(value).unwrap_or_else(|text| text);
            let (expected, reading) = match read {
                Reads::Not => ("empty or false".to_owned(), reading),
                Reads::Instance => (
                    format!(
                        "an instance of {}",
                        if kind.is_empty() {
                            other.map_or_else(String::new, class_text)
                        } else {
                            kind.clone()
                        }
                    ),
                    format!("{reading} ({})", class_of(value)),
                ),
                Reads::Start => (format!("to start with {}", argument()), reading),
                Reads::End => (format!("to end with {}", argument()), reading),
            };
            return Some(Shown::Values {
                expected,
                reading,
                why: None,
            });
        }
        (Check::Compare { .. }, None) | (Check::Each(_), _) => return None,
    };
    let (expected, reading) = if expected_left {
        (value, right)
    } else {
        (right, value)
    };
    let (mut expected_text, mut reading_text) = (text_of(expected), text_of(reading));
    if let (Ok(expected_text), Ok(reading_text)) = (&mut expected_text, &mut reading_text)
        && expected_text == reading_text
    {
        for (text, value) in [(expected_text, expected), (reading_text, reading)] {
            text.push_str(" (");
            text.push_str(&class_of(value));
            text.push(')');
        }
    }
    Some(Shown::Values {
        expected: rule(op, expected_left, expected_text.unwrap_or_else(|text| text)),
        reading: reading_text.unwrap_or_else(|text| text),
        why: met.map(why),
    })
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
fn shown_items(items: &Items, rows: &[Row<'_>], total: usize) -> Shown {
    let heading = if items.any {
        let noun = if total == 1 { "item" } else { "items" };
        format!("none of {total} {noun} holds  {}", items.label)
    } else {
        format!("the first item that breaks  {}", items.label)
    };
    let lines = rows
        .iter()
        .map(|(index, _, item, value)| {
            let item = text_of(item).unwrap_or_else(|text| text);
            if items.bare {
                format!("[{index}]  {item}")
            } else {
                format!(
                    "[{index}]  {}  {}     {}  {item}",
                    items.side,
                    text_of(value).unwrap_or_else(|text| text),
                    items.target
                )
            }
        })
        .collect();
    Shown::Items {
        heading,
        items: lines,
    }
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

/// A reading that [`judge`] judged: whether it held, and what its words need.
pub struct Judged<'a, 'py> {
    pub held: bool,
    words: Words<'a, 'py>,
}

impl Judged<'_, '_> {
    /// What the reading shows when it fails. An expectation of no check shows
    /// nothing.
    pub fn shown(&self) -> Option<Shown> {
        match &self.words {
            Words::Values {
                check,
                value,
                other,
                met,
            } => shown((*check)?, value, *other, met.as_ref()),
            Words::Items { items, rows, read } => Some(shown_items(items, rows, *read)),
        }
    }

    /// The words of the fault of an `all()` that read no item.
    pub fn no_item(&self) -> Option<&str> {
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
