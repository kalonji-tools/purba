//! The warning of each reason that a test suppresses.

use purba_errors::Warning;

use crate::Reason;
use crate::purba_comment::Suppression;

/// `reasons` without each reason that a suppression of `suppressions` turns
/// into a warning, and the warnings that it gives. A test that purba cannot call
/// keeps every reason.
pub fn suppress(reasons: Vec<Reason>, suppressions: &[Suppression]) -> (Vec<Reason>, Vec<Warning>) {
    if reasons.iter().any(Reason::cannot_call) {
        return (reasons, Vec::new());
    }
    let mut kept = Vec::new();
    let mut suppressed: Vec<Warning> = Vec::new();
    for reason in reasons {
        let found = reason
            .check()
            .and_then(|check| suppressions.iter().find(|named| named.check == check.name));
        let Some(suppression) = found else {
            kept.push(reason);
            continue;
        };
        let words = reason.to_string();
        match suppressed
            .iter_mut()
            .find(|verdict| verdict.check == suppression.check)
        {
            Some(verdict) => {
                verdict.words.push_str("; ");
                verdict.words.push_str(&words);
            }
            None => suppressed.push(Warning {
                check: suppression.check.to_owned(),
                words,
                reason: suppression.reason.clone(),
            }),
        }
    }
    (kept, suppressed)
}
