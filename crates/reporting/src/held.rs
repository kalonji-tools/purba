//! PROTOTYPE of #1967, throwaway: the dial `passed-output`, and how a held text prints.

use std::ffi::OsStr;
use std::io::{self, Read, Write};

use purba_config::{Dial, Flag, Variable, kind};

const FLAG: &str = "--passed-output";
const VARIABLE: &str = "PURBA_PASSED_OUTPUT";

/// `--passed-output`, and `PURBA_PASSED_OUTPUT` below it.
pub static PASSED_OUTPUT: Flag<Option<bool>> = Flag::new(
    FLAG,
    |value| match value {
        None => Ok(Some(true)),
        Some(value) => Err(vec![format!(
            "{FLAG} takes no value, not {value}: pass {FLAG} to show what each hidden case wrote"
        )]),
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

/// `passed-output` under `[tool.purba]`.
pub static IN_THE_PROJECT: Dial<Option<bool>> = Dial::new(
    "passed-output",
    |value| read_file(value, " under [tool.purba]"),
    || None,
);

/// `passed-output` in the file of the user or of the system.
pub static IN_A_FILE_OF_THE_MACHINE: Dial<Option<bool>> =
    Dial::new("passed-output", |value| read_file(value, ""), || None);

fn read_file(value: &toml::Value, place: &str) -> Result<Option<bool>, Vec<String>> {
    match value {
        toml::Value::Boolean(on) => Ok(Some(*on)),
        toml::Value::String(_) | toml::Value::Integer(_) | toml::Value::Float(_) => {
            Err(vec![format!(
                "passed-output{place} must be true or false, not {value}: write passed-output = true"
            )])
        }
        _ => Err(vec![format!(
            "passed-output{place} must be true or false, not {}: write passed-output = true",
            kind(value)
        )]),
    }
}

/// Copies `text` to `out`, each line after `indent`, and what follows a `\r` too. It
/// ends the colour that the text left on, and the last line.
pub fn copy(mut text: impl Read, out: &mut impl Write, indent: &[u8]) -> io::Result<()> {
    let mut chunk = [0; 16_384];
    let mut lines = Vec::with_capacity(chunk.len() * 2);
    let (mut before, mut coloured) = (b'\n', false);
    // A `\n` waits for the next byte, so that the colour ends before the last one.
    let mut waits = false;
    loop {
        let length = match text.read(&mut chunk) {
            Ok(length) => length,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if length == 0 {
            break;
        }
        for &byte in &chunk[..length] {
            if waits {
                lines.push(b'\n');
                waits = false;
            }
            if before == b'\n' || (before == b'\r' && byte != b'\n') {
                lines.extend_from_slice(indent);
            }
            coloured |= byte == b'\x1b';
            before = byte;
            if byte == b'\n' {
                waits = true;
            } else {
                lines.push(byte);
            }
        }
        out.write_all(&lines)?;
        lines.clear();
    }
    out.write_all(if coloured { b"\x1b[0m\n" } else { b"\n" })
}
