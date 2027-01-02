//! The dial `cases-at-once`: how many cases of a module purba runs at once. A tester gives
//! it by a flag, by a variable or in the project's file.

use std::ffi::OsStr;

use purba_config::{Dial, Flag, Variable, kind};

const FLAG: &str = "--cases-at-once";
const VARIABLE: &str = "PURBA_CASES_AT_ONCE";

/// The count that the tester gives on the command line or by a variable, if any.
pub static CASES_AT_ONCE: Flag<Option<usize>> = Flag::new(
    FLAG,
    |typed| {
        let typed = typed.unwrap_or_default();
        let way = |count| format!("pass {FLAG} {count}");
        read(typed)
            .map(Some)
            .ok_or_else(|| vec![refusal(FLAG, typed, typed == AUTO, way)])
    },
    Variable::new(VARIABLE, read_variable, || None),
);

/// `cases-at-once` under `[tool.purba]`, and the count of a run that no level sets.
pub static PROJECT_CASES_AT_ONCE: Dial<usize> = Dial::new(
    "cases-at-once",
    |value| {
        let whole = value.as_integer();
        let count = whole.and_then(|whole| usize::try_from(whole).ok());
        count.filter(|count| *count > 0).ok_or_else(|| {
            let text = value.as_str();
            let shown = text
                .map(|text| format!("{text:?}"))
                .or_else(|| whole.map(|whole| whole.to_string()))
                .or_else(|| value.as_float().map(|number| number.to_string()))
                .unwrap_or_else(|| kind(value).to_owned());
            let way = |count| format!("write cases-at-once = {count}");
            let name = "cases-at-once under [tool.purba]";
            vec![refusal(name, &shown, text == Some(AUTO), way)]
        })
    },
    || 1,
);

/// What other runners take for the count of the cores.
const AUTO: &str = "auto";

fn read_variable(value: &OsStr) -> Result<Option<usize>, Vec<String>> {
    if value.is_empty() {
        return Ok(None);
    }
    let text = value.to_string_lossy();
    let way = |count| format!("set {VARIABLE}={count}");
    read(&text)
        .map(Some)
        .ok_or_else(|| vec![refusal(VARIABLE, &text, text == AUTO, way)])
}

/// The count that `text` writes in digits alone.
fn read(text: &str) -> Option<usize> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    let count = digits.then(|| text.parse().ok()).flatten();
    count.filter(|count| *count > 0)
}

fn refusal(name: &str, value: &str, auto: bool, way: impl Fn(u8) -> String) -> String {
    let not = if value.is_empty() {
        String::new()
    } else {
        format!(", not {value}")
    };
    let hint = if auto {
        format!("purba has no \"{AUTO}\"; {}", way(4))
    } else {
        format!(
            "{} to run one case at a time, or 4 to run 4 at once",
            way(1)
        )
    };
    format!("{name} must be a whole number of 1 or more{not}: {hint}")
}
