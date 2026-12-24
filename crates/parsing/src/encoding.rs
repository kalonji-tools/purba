//! The encoding of a test module, and the text of its bytes in that encoding.

use std::ffi::CString;
use std::fmt;

use pyo3::Python;
use pyo3::types::{PyBytes, PyString, PyStringMethods};

use crate::Error;

/// Why the bytes of a module give no text, in the words of the interpreter's
/// codec, or in purba's.
#[derive(Debug)]
pub struct DecodeError {
    message: String,
}

impl DecodeError {
    pub(crate) fn error(message: impl Into<String>) -> Error {
        Error::Decode(Self {
            message: message.into(),
        })
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SyntaxError: {}", self.message)
    }
}

/// The error of a module read as UTF-8 whose byte at `at` starts no UTF-8
/// character. It names that byte and its line.
//
// CPython 3.14.1 checks each byte, a byte of a comment too, and gives these
// words. It turns `\r\n` and `\r` into `\n` first, then counts a line at `\n`.
// https://github.com/python/cpython/blob/v3.14.1/Parser/tokenizer/helpers.c#L529-L535
// https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L236-L239
// https://github.com/python/cpython/blob/v3.14.4/Parser/tokenizer/helpers.c#L519-L520
pub fn not_utf_8(bytes: &[u8], at: usize) -> Error {
    let ends = bytes[..at]
        .iter()
        .enumerate()
        .filter(|&(index, &byte)| {
            byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n'))
        })
        .count();
    DecodeError::error(format!(
        "Non-UTF-8 code starting with '\\x{:02x}' on line {}, but no encoding declared; \
         see https://peps.python.org/pep-0263/ for details",
        bytes[at],
        ends + 1
    ))
}

/// The text of `bytes` in the text encoding `name`, as the interpreter's codec
/// of that name gives it.
//
// `PyUnicode_FromEncodedObject` decodes through `PyUnicode_Decode`, which
// refuses a codec that is not a text encoding, as CPython's reader does.
// https://github.com/python/cpython/blob/v3.14.0/Objects/unicodeobject.c#L3712
pub fn decode(bytes: &[u8], name: &str) -> Result<String, Error> {
    let name = CString::new(name).expect("a declared name holds no NUL");
    Python::attach(|py| {
        PyString::from_encoded_object(&PyBytes::new(py, bytes), Some(&name), None)
            .and_then(|text| text.to_str().map(str::to_owned))
            .map_err(|error| DecodeError::error(error.value(py).to_string()))
    })
}

/// The encoding that the module declares, if it declares one.
//
// CPython reads a declaration only in a line that holds only a comment. It
// reads line 1, and line 2 when line 1 is blank or holds a comment with no
// declaration. A line ends at `\r\n`, `\r` or `\n`.
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L212-L239
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L334-L380
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L386-L434
pub fn declared_encoding(bytes: &[u8]) -> Option<String> {
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    for line in lines(text).take(2) {
        let start = skip(line, b" \t\x0c");
        match start.first() {
            Some(b'#') => {
                if let Some(name) = coding_name(start) {
                    return Some(name);
                }
            }
            None => {}
            Some(_) => return None,
        }
    }
    None
}

/// The lines of `text`, each without its end: `\r\n`, `\r` or `\n`.
fn lines(mut text: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let end = text
            .iter()
            .position(|&byte| byte == b'\n' || byte == b'\r')
            .unwrap_or(text.len());
        let (line, rest) = text.split_at(end);
        text = rest
            .strip_prefix(b"\r\n")
            .or_else(|| rest.get(1..))
            .unwrap_or_default();
        Some(line)
    })
}

/// `bytes` after each leading byte that is one of `these`.
fn skip<'a>(bytes: &'a [u8], these: &[u8]) -> &'a [u8] {
    let start = bytes
        .iter()
        .position(|byte| !these.contains(byte))
        .unwrap_or(bytes.len());
    &bytes[start..]
}

/// The name after the first `coding:` or `coding=` of a comment.
fn coding_name(comment: &[u8]) -> Option<String> {
    (0..comment.len()).find_map(|at| {
        let after = comment[at..].strip_prefix(b"coding")?;
        let (&mark, rest) = after.split_first()?;
        if mark != b':' && mark != b'=' {
            return None;
        }
        let rest = skip(rest, b" \t");
        let end = rest
            .iter()
            .position(|&byte| !(byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)))
            .unwrap_or(rest.len());
        (end > 0).then(|| String::from_utf8_lossy(&rest[..end]).into_owned())
    })
}

/// Whether the tokenizer of `CPython` decodes a module that declares `name`
/// itself, as UTF-8, and gives no codec the bytes.
pub fn the_tokenizer_reads_as_utf_8(name: &str) -> bool {
    let tokenizer: String = name
        .chars()
        .take(12)
        .map(|c| {
            if c == '_' {
                '-'
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect();
    tokenizer == "utf-8" || tokenizer.starts_with("utf-8-")
}

/// Whether a module that declares `name` is decoded with UTF-8. `marked` says
/// whether the file starts with a byte order mark.
//
// The tokenizer of CPython takes `utf-8` and `utf-8-…`, in any case and with
// `_` for `-`. After a mark, it refuses any other name. Without a mark, it
// gives any other name to `codecs`. The names that follow are the codecs
// `utf_8` and `utf_8_sig`, which both decode UTF-8, and the aliases of `utf_8`.
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L304-L320
// https://github.com/python/cpython/blob/v3.14.0/Parser/tokenizer/helpers.c#L423-L431
// https://github.com/python/cpython/blob/v3.14.0/Lib/encodings/aliases.py#L540-L546
pub fn means_utf_8(name: &str, marked: bool) -> bool {
    if the_tokenizer_reads_as_utf_8(name) {
        return true;
    }
    if marked {
        return false;
    }
    // `codecs` lowers the case, and turns each run of characters other than
    // letters, digits and `.` into one `_`. It looks up an alias as that name,
    // or with `.` as `_`, and a module only as that name, with no `.`.
    // https://github.com/python/cpython/blob/v3.14.0/Objects/unicodeobject.c#L3596-L3640
    // https://github.com/python/cpython/blob/v3.14.0/Lib/encodings/__init__.py#L71-L95
    let mut codec = String::new();
    let mut gap = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '.' {
            if gap && !codec.is_empty() {
                codec.push('_');
            }
            gap = false;
            codec.push(c.to_ascii_lowercase());
        } else {
            gap = true;
        }
    }
    let alias = |key: &str| {
        matches!(
            key,
            "u8" | "utf" | "utf8" | "utf8_ucs2" | "utf8_ucs4" | "cp65001"
        )
    };
    matches!(codec.as_str(), "utf_8" | "utf_8_sig")
        || alias(&codec)
        || alias(&codec.replace('.', "_"))
}
