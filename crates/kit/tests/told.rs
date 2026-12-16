use std::ffi::CStr;

use pyo3::{PyErr, Python};

/// An empty note, and a note that ends in a newline.
const EMPTY: &CStr = c"
error = ValueError('x')
error.add_note('')
error.add_note('a\\n')
raise error
";

/// A `SyntaxError` with a note.
const SYNTAX: &CStr = c"
try:
    compile('x x', 'm.py', 'exec')
except SyntaxError as error:
    error.add_note('a note')
    raise
";

/// An exception whose notes raise as the traceback walks them.
const UNREAD: &CStr = c"
class Unread(list):
    def __iter__(self):
        raise RuntimeError('unread')

error = NameError('name counts is not defined')
error.__notes__ = Unread(['a note'])
raise error
";

/// The exception that `code` raises.
fn raised(py: Python<'_>, code: &CStr) -> PyErr {
    py.run(code, None, None)
        .expect_err("the code ends in a raise")
}

#[test]
fn each_note_keeps_its_empty_lines_as_python_prints_them() {
    Python::initialize();
    Python::attach(|py| {
        let told = purba_kit::told(&raised(py, EMPTY));
        assert_eq!(
            told.text, "ValueError: x",
            "a ValueError gets no suggestion"
        );
        assert_eq!(
            told.notes,
            ["", "a", ""],
            "an empty note gives an empty line, and so does the newline that ends a note"
        );
    });
}

#[test]
fn a_syntax_error_keeps_purbas_words_and_its_notes() {
    Python::initialize();
    Python::attach(|py| {
        let err = raised(py, SYNTAX);
        let told = purba_kit::told(&err);
        assert_eq!(
            told.text,
            err.to_string(),
            "a SyntaxError gets no suggestion"
        );
        assert_eq!(told.notes, ["a note"], "a SyntaxError keeps its notes");
    });
}

#[test]
fn an_exception_that_python_cannot_print_keeps_purbas_words_and_no_note() {
    Python::initialize();
    Python::attach(|py| {
        let told = purba_kit::told(&raised(py, UNREAD));
        assert_eq!(
            told.text, "NameError: name counts is not defined",
            "purba's words stay when the traceback raises"
        );
        assert!(
            told.notes.is_empty(),
            "no note prints when the traceback raises: {:?}",
            told.notes
        );
    });
}
