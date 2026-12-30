//! The dial `random-seed`: the seed of a run, which a tester gives by a flag or
//! by a variable, and by no file.

use std::ffi::OsStr;

use purba_config::{Dial, Flag, Variable};

const FLAG: &str = "--random-seed";
const VARIABLE: &str = "PURBA_RANDOM_SEED";

/// The seed that the tester gives, or `None` where the run draws one.
pub static RANDOM_SEED: Flag<Option<u32>> = Flag::new(
    FLAG,
    |typed| {
        read(typed.unwrap_or_default()).map(Some).ok_or_else(|| {
            let hint = "pass the seed that a run printed, or no --random-seed for a new one";
            vec![refusal(FLAG, typed.unwrap_or_default(), hint)]
        })
    },
    Variable::new(VARIABLE, read_variable, || None),
);

/// `random-seed` under `[tool.purba]`, which refuses each value.
pub static NO_RANDOM_SEED: Dial<()> = Dial::new(
    "random-seed",
    |value| {
        let seed = value.as_integer().and_then(|seed| u32::try_from(seed).ok());
        Err(vec![format!(
            "random-seed under [tool.purba] would give each run the same random values: \
             remove it, and pass {FLAG} {} to repeat one run",
            seed.unwrap_or(81)
        )])
    },
    || (),
);

fn read_variable(value: &OsStr) -> Result<Option<u32>, Vec<String>> {
    if value.is_empty() {
        return Ok(None);
    }
    value.to_str().and_then(read).map(Some).ok_or_else(|| {
        let hint = "set the seed that a run printed, or unset it for a new one";
        vec![refusal(VARIABLE, &value.to_string_lossy(), hint)]
    })
}

/// The seed that `text` writes in digits alone.
fn read(text: &str) -> Option<u32> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
}

fn refusal(name: &str, value: &str, hint: &str) -> String {
    let not = if value.is_empty() {
        String::new()
    } else {
        format!(", not {value}")
    };
    format!(
        "{name} must be a whole number from 0 to {}{not}: {hint}",
        u32::MAX
    )
}
