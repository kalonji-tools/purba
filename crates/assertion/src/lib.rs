//! Assertion: rewrites the asserts of a module, and loads the rewritten module.
//! An assert at the end of a test's body, or at the end of the body of a `with`
//! just before such asserts, is an expectation. A tuple assert is never an
//! expectation. An expectation becomes a reading that execution compares.
//! Every other assert, except a tuple assert, keeps a mark that records that it
//! ran, and whether it held. A step follows each statement of a test before its first expectation,
//! and each item of each `with` of a test is wrapped, so that the case sees its
//! hooks and its `with`s.

mod load;
mod rewrite;

pub use load::{
    Loaded, LoadedTest, Readers, Readings, Replaced, Swallowed, Verdict, Watched, load, load_shown,
};
pub use rewrite::{Rewrite, Try, rewrite};

/// The name that each marked assert calls.
const RAN: &str = "_purba_ran";
/// The name that each expectation calls with its reading.
const READ: &str = "_purba_read";
/// The name that each expectation calls first, to learn whether it reads.
const READS: &str = "_purba_reads";
/// The name that a test calls after each statement before its first
/// expectation, with the line of the statement.
const STEP: &str = "_purba_step";
/// The name that wraps each item of each `with` of a test, with the line of
/// the `with`.
const WITH: &str = "_purba_with";
/// The name that the one statement of a `try` of one path calls when it did
/// not raise, with the index of the `try`.
const MISSED: &str = "_purba_missed";

/// Prototype: the words of a case whose child purba cannot wait for. A reader
/// gives `Some(index)` of the expectation that it read, which execution puts
/// in place of the marker `\u{1}<index>\u{1}`. The test's own process gives
/// `None`. The words are the form of the build: `PURBA_PROTO_WORDS` A (or
/// unset), B or C.
#[must_use]
pub fn reaped_words(reader: Option<usize>, error: &std::io::Error) -> String {
    let words = option_env!("PURBA_PROTO_WORDS");
    match (reader, words) {
        (Some(index), Some("B")) => format!(
            "[reaped] a wait in the test took the process that purba forked to read \
             \u{1}{index}\u{1} alone; leave purba's children unwaited"
        ),
        (None, Some("B")) => "[reaped] a wait in the module took the test's process that \
                              purba forked; leave purba's children unwaited"
            .to_owned(),
        (Some(index), Some("C")) => format!(
            "purba cannot wait for the reader of \u{1}{index}\u{1}: {error}; \
             something in the test waited for it first"
        ),
        (None, Some("C")) => format!(
            "purba cannot wait for the test's process: {error}; \
             something in the module waited for it first"
        ),
        (Some(_), _) => {
            format!("purba cannot wait for the process that read an expectation alone: {error}")
        }
        (None, _) => format!("purba cannot wait for the test's process: {error}"),
    }
}

/// Panics in a build with the feature `fault`, when `PURBA_FAULT` is
/// `setting`. The faults `rewrite` and `assert` panic here.
fn fault(setting: &str) {
    if cfg!(feature = "fault")
        && std::env::var_os("PURBA_FAULT").is_some_and(|value| value == setting)
    {
        panic!("PURBA_FAULT={setting}");
    }
}
