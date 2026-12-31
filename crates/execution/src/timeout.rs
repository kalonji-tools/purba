//! The dial `timeout`: how long a case, a load or an end may run. A tester gives
//! it by a flag, by a variable or in the project's file, and selection reads the
//! comment above a test.

use std::ffi::OsStr;

use purba_config::{Dial, Flag, Seconds, Variable, kind};

const FLAG: &str = "--timeout";
const VARIABLE: &str = "PURBA_TIMEOUT";

/// The limit that the tester gives on the command line or by a variable, if any.
pub static TIMEOUT: Flag<Option<Seconds>> = Flag::new(
    FLAG,
    |typed| {
        let typed = typed.unwrap_or_default();
        Seconds::read(typed).map(Some).ok_or_else(|| {
            let meant = Seconds::meant(typed).get();
            vec![refusal(FLAG, typed, &format!("pass {FLAG} {meant}s"))]
        })
    },
    Variable::new(VARIABLE, read_variable, || None),
);

/// `timeout` under `[tool.purba]`, and the limit of a run that no level sets.
pub static PROJECT_TIMEOUT: Dial<Seconds> = Dial::new(
    "timeout",
    |value| {
        let text = value.as_str();
        text.and_then(Seconds::read).ok_or_else(|| {
            let whole = value.as_integer().map(|number| number.to_string());
            let number = whole.or_else(|| value.as_float().map(|number| number.to_string()));
            let meant = Seconds::meant(text.or(number.as_deref()).unwrap_or_default());
            let shown = text.map(|text| format!("{text:?}")).or(number);
            let shown = shown.unwrap_or_else(|| kind(value).to_owned());
            let hint = format!("write timeout = \"{meant}\"");
            vec![refusal("timeout under [tool.purba]", &shown, &hint)]
        })
    },
    || Seconds::new(60),
);

fn read_variable(value: &OsStr) -> Result<Option<Seconds>, Vec<String>> {
    if value.is_empty() {
        return Ok(None);
    }
    let text = value.to_string_lossy();
    Seconds::read(&text).map(Some).ok_or_else(|| {
        let hint = format!("set {VARIABLE}={}s", Seconds::meant(&text).get());
        vec![refusal(VARIABLE, &text, &hint)]
    })
}

fn refusal(name: &str, value: &str, hint: &str) -> String {
    let not = if value.is_empty() {
        String::new()
    } else {
        format!(", not {value}")
    };
    format!("{name} must be {}{not}: {hint}", Seconds::MUST_BE)
}
