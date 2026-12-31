//! What a case or a load wrote: the dial that shows what purba hides, and how a text prints.

use std::ffi::OsStr;
use std::io::{self, ErrorKind, Read, Write};

use purba_config::{Dial, Flag, Variable, kind};

const FLAG: &str = "--passed-output";
const VARIABLE: &str = "PURBA_PASSED_OUTPUT";

/// `passed-output` on the command line, and in the environment below it. `None` where
/// neither sets it.
pub static PASSED_OUTPUT: Flag<Option<bool>> = Flag::new(
    FLAG,
    |value| {
        let Some(value) = value else {
            return Ok(Some(true));
        };
        let not = if value.is_empty() {
            String::new()
        } else {
            format!(", not {value}")
        };
        Err(vec![format!(
            "{FLAG} takes no value{not}: pass {FLAG} to show what each hidden case wrote"
        )])
    },
    Variable::new(VARIABLE, read_variable, || None),
);

fn read_variable(value: &OsStr) -> Result<Option<bool>, Vec<String>> {
    match value.to_str() {
        Some("1") => Ok(Some(true)),
        Some("0") => Ok(Some(false)),
        Some("") => Ok(None),
        _ => Err(vec![format!(
            "{VARIABLE} must be 1 or 0, not {}: set 1 to show what each hidden case wrote",
            value.display()
        )]),
    }
}

/// `passed-output` under `[tool.purba]`. `None` where the project does not set it.
pub static PASSED_OUTPUT_OF_THE_PROJECT: Dial<Option<bool>> = Dial::new(
    "passed-output",
    |value| read_file(value, " under [tool.purba]"),
    || None,
);

/// `passed-output` in the user's file and in the system's file.
pub static PASSED_OUTPUT_OF_THE_MACHINE: Dial<Option<bool>> =
    Dial::new("passed-output", |value| read_file(value, ""), || None);

/// `place` says which table of the file holds the key.
fn read_file(value: &toml::Value, place: &str) -> Result<Option<bool>, Vec<String>> {
    let wrong = match value {
        toml::Value::Boolean(on) => return Ok(Some(*on)),
        toml::Value::Array(_) | toml::Value::Table(_) => kind(value).to_owned(),
        _ => value.to_string(),
    };
    Err(vec![format!(
        "passed-output{place} must be true or false, not {wrong}: write passed-output = true"
    )])
}

/// Copies `text` to `out`, and writes `indent` at the start of each line and after each `\r`
/// that no `\n` follows. It ends the last line, and before that the colour that the text left
/// on.
pub fn copy(mut text: impl Read, out: &mut impl Write, indent: &[u8]) -> io::Result<()> {
    let mut chunk = [0; 16_384];
    let mut shown = Vec::with_capacity(chunk.len());
    let (mut before, mut coloured) = (b'\n', false);
    // A `\n` waits for the next byte, so that the end of the colour comes before the last one.
    let mut waits = false;
    loop {
        let length = match text.read(&mut chunk) {
            Ok(0) => break,
            Ok(length) => length,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        for &byte in &chunk[..length] {
            if waits {
                shown.push(b'\n');
            }
            if before == b'\n' || (before == b'\r' && byte != b'\n') {
                shown.extend_from_slice(indent);
            }
            coloured |= byte == b'\x1b';
            before = byte;
            waits = byte == b'\n';
            if !waits {
                shown.push(byte);
            }
        }
        out.write_all(&shown)?;
        shown.clear();
    }
    out.write_all(if coloured { b"\x1b[0m\n" } else { b"\n" })
}
