//! Reporting: prints one line for each test, for each module that stopped
//! before its tests, and for the error of each thread. It prints each line as
//! it takes it, then prints a count and renders the exit code. Below the count,
//! a line can name the command that runs the failures again, and the seed that
//! repeats what the run drew. Reporting prints
//! `interrupted` for a test that an interrupt landed in. It prints no line for
//! an unreached test. The count names it.

mod wrote;

pub use wrote::{PASSED_OUTPUT, PASSED_OUTPUT_OF_THE_MACHINE, PASSED_OUTPUT_OF_THE_PROJECT};

use std::fmt::{self, Display, Write as _};
use std::io::{self, Write};
use std::iter;

use purba_errors::{Error, Kind, Outcome, Shown, Tally, Warning};

/// A write that the writer refused, and the exit code of what the run met by
/// then: 125 after an internal error, and 3 otherwise.
#[derive(Debug)]
pub struct Refused {
    pub error: io::Error,
    pub code: u8,
}

/// The line of an error, with its text on one line, and each line under it,
/// such as the frame that it came from, as under a `raised` line.
struct Reason<'a>(&'a Error);

impl Display for Reason<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0.line_with(one_line))?;
        for line in self.0.frame().into_iter().flat_map(str::lines) {
            write!(formatter, "\n    {}", one_line(line))?;
        }
        Ok(())
    }
}

/// The line that names `test` each time that its case calls a debugger. The process of the
/// case writes it to the terminal, since the case still runs.
pub fn in_the_debugger(test: &impl Display) -> String {
    format!("{test} in the debugger\n")
}

/// How a tester runs the tests of the run again.
#[derive(Debug, Clone, Copy)]
pub struct Rerun<'a> {
    /// The file that holds the failures, unless the run left it alone.
    pub file: Option<&'a str>,
    /// The arguments that the tester typed, for a shell, but the seed.
    pub typed: &'a str,
    /// The seed of the run, unless no code of a test module ran.
    pub seed: Option<u32>,
}

impl Rerun<'_> {
    /// Its two lines, where `failures` counts what the file holds. No line
    /// names the arguments of a run with no seed.
    fn lines(&self, failures: Option<&str>) -> String {
        let seed = self.seed.map(|seed| format!("--random-seed {seed}"));
        let command = match (self.file.zip(failures), &seed) {
            (Some((file, failures)), _) => format!("rerun {failures}: purba @{file}"),
            (None, Some(_)) if self.typed.is_empty() => "rerun: purba".to_owned(),
            (None, Some(_)) => format!("rerun: purba {}", self.typed),
            (None, None) => return String::new(),
        };
        seed.map_or_else(
            || format!("{command}\n"),
            |seed| format!("{command} {seed}\n{seed} repeats any random values of this run\n"),
        )
    }
}

/// Prints each test beside its outcome or error to `out`, each module that
/// stopped before its tests, and the error of each thread, as it takes them,
/// then the count.
///
/// Keeps the tally, and what a query of the failures names: the id of each case
/// that failed or raised, of each blocked test and of each case with an error
/// under it, and the path of each test file with an error of its own.
pub struct Report<W: Write> {
    out: W,
    tally: Tally,
    failures: Vec<String>,
    /// The errors that blocked no test, of the cases and files in `failures`.
    beside: Tally,
    /// Whether the last case counts against the run.
    counts: bool,
    /// The value of `passed-output`.
    shows_hidden: bool,
}

impl<W: Write> Report<W> {
    /// A report that prints to `out`.
    pub fn new(out: W) -> Self {
        Self {
            out,
            tally: Tally::default(),
            failures: Vec::new(),
            beside: Tally::default(),
            counts: false,
            shows_hidden: false,
        }
    }

    /// The id of each case and the path of each test file that a query of the
    /// failures names so far, in the order of their lines.
    #[must_use]
    pub fn failures(&self) -> &[String] {
        &self.failures
    }

    /// The exit code of a run that an invocation error stops now: 125 after an
    /// internal error, and 3 otherwise, as for a refused write.
    #[must_use]
    pub const fn stopped_code(&self) -> u8 {
        exit_code(&Tally {
            invocation_errors: self.tally.invocation_errors + 1,
            ..self.tally
        })
    }

    /// Takes a case whole. Adds `test` to the tally beside its outcome or its
    /// own error, and writes its line. Under the line, it writes each of
    /// `notices`, then each verdict that a suppression turned into a warning:
    /// those of `selected`, which selection judged, then those of `executed`,
    /// which execution judged.
    ///
    /// # Errors
    ///
    /// When `out` refuses a write or a flush. Nothing is written after it.
    pub fn case<T: Display>(
        &mut self,
        test: &T,
        result: &Result<Outcome, Error>,
        notices: &[String],
        selected: &[Warning],
        executed: &[Warning],
    ) -> Result<(), Refused> {
        self.counts = !matches!(
            result.as_ref().map(Outcome::kind),
            Ok(Kind::Passed | Kind::KnownFailure { .. } | Kind::Skipped { .. })
        );
        self.line(test, result)?;
        for notice in notices {
            self.noticed(notice)?;
        }
        for warning in selected.iter().chain(executed) {
            self.warned(warning)?;
        }
        Ok(())
    }

    /// Adds `test` to the tally, beside its outcome or its own error, and
    /// writes its line and flushes it.
    fn line<T: Display>(
        &mut self,
        test: &T,
        result: &Result<Outcome, Error>,
    ) -> Result<(), Refused> {
        self.add(test, result.as_ref().map(Outcome::kind))
    }

    /// Adds an error to the tally, beside `subject`, counts no blocked test, and
    /// writes its line and flushes it. `subject` is what the error charges: a
    /// test, a module, a folder, a `pyproject.toml`, or a function whose name
    /// is near `test`.
    ///
    /// # Errors
    ///
    /// When `out` refuses the write or the flush.
    pub fn error<S: Display>(&mut self, subject: &S, error: &Error) -> Result<(), Refused> {
        self.tally.add_error(error);
        let written = writeln!(self.out, "{subject} {}", Reason(error));
        self.flushed(written)
    }

    /// [`Report::error`], for an error that blocks no test. A query of the
    /// failures names `rerun`: the id of the case that the error charges, or the
    /// path of the test file.
    ///
    /// # Errors
    ///
    /// When `out` refuses the write or the flush.
    pub fn error_beside<S: Display>(
        &mut self,
        subject: &S,
        rerun: &impl Display,
        error: &Error,
    ) -> Result<(), Refused> {
        self.counts = true;
        self.beside.add_error(error);
        let rerun = rerun.to_string();
        if !self.failures.contains(&rerun) {
            self.failures.push(rerun);
        }
        self.error(subject, error)
    }

    /// Says whether `passed-output` shows the text of a case that purba hides.
    pub const fn show_hidden(&mut self, shows: bool) {
        self.shows_hidden = shows;
    }

    /// Takes `text`, what the last case wrote, after each other line of that case. Writes it
    /// when the case counts against the run, when `CPython` itself wrote in it, or under
    /// `passed-output`. Else it reads none of it.
    ///
    /// # Errors
    ///
    /// When `text` refuses a read, or `out` a write or a flush.
    pub fn wrote(&mut self, text: impl io::Read, by_cpython: bool) -> Result<(), Refused> {
        if self.counts || by_cpython || self.shows_hidden {
            self.set_in(text)
        } else {
            Ok(())
        }
    }

    /// Takes `text`, what a load that passed wrote, or what the module's own process wrote as
    /// it ended. `lined` says whether a line of the module stands above it. With none, it
    /// prints alone, and only when `shows` says so.
    ///
    /// # Errors
    ///
    /// Those of [`Report::wrote`].
    pub fn load_wrote(
        &mut self,
        text: impl io::Read,
        lined: bool,
        shows: bool,
    ) -> Result<(), Refused> {
        if lined {
            self.set_in(text)
        } else if shows {
            let written = wrote::copy(text, &mut self.out, b"");
            self.flushed(written)
        } else {
            Ok(())
        }
    }

    /// Writes `text` below `wrote:`, and flushes it.
    fn set_in(&mut self, text: impl io::Read) -> Result<(), Refused> {
        let written = self
            .out
            .write_all(b"    wrote:\n")
            .and_then(|()| wrote::copy(text, &mut self.out, b"      "));
        self.flushed(written)
    }

    /// Writes `words`, a notice of the run, as `⚠ <words>`, and flushes it. It
    /// changes no count and no exit code.
    ///
    /// # Errors
    ///
    /// When `out` refuses the write or the flush.
    pub fn notice(&mut self, words: &str) -> Result<(), Refused> {
        let written = writeln!(self.out, "\u{26a0} {}", one_line(words));
        self.flushed(written)
    }

    /// Writes the line that counts the `files` that the query of `system`
    /// under `[tool.purba.platform]` leaves out, and flushes it. It changes no
    /// count and no exit code.
    ///
    /// # Errors
    ///
    /// When `out` refuses the write or the flush.
    pub fn left_out(&mut self, system: &str, files: usize) -> Result<(), Refused> {
        let written = writeln!(
            self.out,
            "[tool.purba.platform] leaves out {files} file{} on {system}",
            plural(files)
        );
        self.flushed(written)
    }

    /// Takes `module`, which `error` stopped before any test of it ran. Writes
    /// the error once, then the error of each thread that its load took, then what the
    /// load `wrote`, then each of `tests` as blocked, each on its own line, and adds each
    /// to the tally.
    ///
    /// # Errors
    ///
    /// When `out` refuses a write or a flush. Nothing is written after it.
    pub fn stopped<M: Display, T: Display>(
        &mut self,
        module: &M,
        error: &Error,
        threads: &[Error],
        wrote: Option<impl io::Read>,
        tests: &[T],
    ) -> Result<(), Refused> {
        self.error(module, error)?;
        for thread in threads {
            // The tests that `error` blocked bring this error back too.
            self.beside.add_error(thread);
            self.error(module, thread)?;
        }
        if let Some(wrote) = wrote {
            self.set_in(wrote)?;
        }
        for test in tests {
            self.blocked(test, format_args!("{module} did not load"))?;
        }
        Ok(())
    }

    /// Takes `tests` of `module`, which no call reached, because the module's
    /// process ended as `error` says. Writes the error once, unless the line of
    /// a case already `named` it, then each of `tests` as blocked by it, and
    /// adds each to the tally.
    ///
    /// # Errors
    ///
    /// When `out` refuses a write or a flush. Nothing is written after it.
    pub fn ended<M: Display, T: Display>(
        &mut self,
        module: &M,
        error: &Error,
        named: bool,
        tests: &[T],
    ) -> Result<(), Refused> {
        if !named {
            self.error(module, error)?;
        }
        for test in tests {
            self.blocked(test, error)?;
        }
        Ok(())
    }

    /// Adds `test` to the tally as blocked by `cause`, and writes its line and
    /// flushes it.
    ///
    /// # Errors
    ///
    /// When `out` refuses the write or the flush.
    pub fn blocked<T: Display>(&mut self, test: &T, cause: impl Display) -> Result<(), Refused> {
        self.tally.add_blocked();
        self.failures.push(test.to_string());
        let written = writeln!(self.out, "{test} blocked: {cause}");
        self.flushed(written)
    }

    /// Writes `words`, a notice of the case, under its line as `⚠ <words>`. It
    /// changes no count and no exit code.
    fn noticed(&mut self, words: &str) -> Result<(), Refused> {
        let written = writeln!(self.out, "    \u{26a0} {}", one_line(words));
        self.flushed(written)
    }

    /// Adds one suppressed verdict to the tally. Writes it under the line of
    /// its case as `⚠ suppressed [<check>] <words>`, then `reason: <reason>` on
    /// the next line. It changes no exit code.
    fn warned(&mut self, warning: &Warning) -> Result<(), Refused> {
        self.tally.add_suppressed();
        let written = write!(
            self.out,
            "    \u{26a0} suppressed [{}] {}\n      reason: {}\n",
            warning.check,
            one_line(&warning.words),
            one_line(&warning.reason)
        );
        self.flushed(written)
    }

    /// Adds a test that the run never reached to the tally. It writes no line.
    pub const fn unreached(&mut self) {
        self.tally.add_unreached();
    }

    fn add<T: Display>(&mut self, test: &T, result: Result<&Kind, &Error>) -> Result<(), Refused> {
        self.tally.add(result);
        if matches!(
            result,
            Ok(Kind::Failed { .. }
                | Kind::Raised { .. }
                | Kind::KnownFailurePassed
                | Kind::TimedOut { .. })
                | Err(_)
        ) {
            self.failures.push(test.to_string());
        }
        let out = &mut self.out;
        let written = match result {
            Ok(Kind::Passed) => writeln!(out, "{test} passed"),
            Ok(Kind::Failed { asserts }) => {
                let mut lines = format!("{test} failed\n");
                for quote in asserts {
                    let _ = writeln!(lines, "    {}", one_line(&quote.assert));
                    match &quote.shown {
                        Some(Shown::Values {
                            expected,
                            reading,
                            why,
                        }) => {
                            let _ = writeln!(lines, "      expected  {}", one_line(expected));
                            let _ = writeln!(lines, "      reading   {}", one_line(reading));
                            if let Some(why) = why {
                                let _ = writeln!(lines, "      why       {}", one_line(why));
                            }
                        }
                        Some(Shown::Items { heading, items }) => {
                            for line in iter::once(heading).chain(items) {
                                let _ = writeln!(lines, "      {}", one_line(line));
                            }
                        }
                        Some(Shown::Notes(notes)) => {
                            for line in notes {
                                let _ = writeln!(lines, "      {}", one_line(line));
                            }
                        }
                        None => {}
                    }
                }
                out.write_all(lines.as_bytes())
            }
            Ok(Kind::Raised { exception, whence }) => {
                let mut lines = format!("{test} raised: {}\n", one_line(exception));
                for line in whence.iter().flat_map(|whence| whence.lines()) {
                    let _ = writeln!(lines, "    {}", one_line(line));
                }
                out.write_all(lines.as_bytes())
            }
            Ok(Kind::KnownFailure { reason }) => {
                writeln!(out, "{test} known failure: {}", one_line(reason))
            }
            Ok(Kind::KnownFailurePassed) => writeln!(
                out,
                "{test} failed: a known failure passed, so remove its mark"
            ),
            Ok(Kind::Skipped { reason }) => writeln!(out, "{test} skipped: {}", one_line(reason)),
            Ok(Kind::TimedOut {
                limit,
                killed,
                rows,
            }) => {
                let mut lines = format!("{test} timed out: {limit} s");
                if *killed {
                    lines.push_str("; it went on when asked to stop, so purba killed it");
                }
                lines.push('\n');
                for row in rows.iter().flat_map(|rows| rows.lines()) {
                    let _ = writeln!(lines, "    {}", one_line(row));
                }
                out.write_all(lines.as_bytes())
            }
            Ok(Kind::Interrupted) => writeln!(out, "{test} interrupted"),
            Err(error) => writeln!(out, "{test} {}", Reason(error)),
        };
        self.flushed(written)
    }

    /// Flushes `out` after a write. A refused write or flush counts as an
    /// invocation error, and carries the exit code of the run so far.
    fn flushed(&mut self, written: io::Result<()>) -> Result<(), Refused> {
        written.and_then(|()| self.out.flush()).map_err(|error| {
            self.tally.add_invocation_error();
            Refused {
                error,
                code: exit_code(&self.tally),
            }
        })
    }

    /// Writes the count and flushes it. Returns the exit code of the run.
    ///
    /// # Errors
    ///
    /// When `out` refuses the write or the flush.
    pub fn finish(mut self) -> Result<u8, Refused> {
        let written = writeln!(self.out, "{}", count_line(&self.tally));
        self.flushed(written)?;
        Ok(exit_code(&self.tally))
    }

    /// [`Report::finish`], then the lines of `rerun`, unless the run passed or
    /// ran no case. The first counts what the file of the failures holds, in the
    /// words of the count.
    ///
    /// # Errors
    ///
    /// When `out` refuses a write or a flush.
    pub fn finish_with_rerun(mut self, rerun: &Rerun<'_>) -> Result<u8, Refused> {
        let written = writeln!(self.out, "{}", count_line(&self.tally));
        self.flushed(written)?;
        let code = exit_code(&self.tally);
        // A run of skipped cases alone exits 2, and has nothing to repeat.
        if !matches!(code, 0 | 2) || rerun.file.is_none() {
            let &Tally {
                failed,
                raised,
                timed_out,
                blocked,
                ..
            } = &self.tally;
            let mut counted: Vec<String> = [
                (failed, "failed"),
                (raised, "raised"),
                (timed_out, "timed out"),
                (blocked, "blocked"),
            ]
            .into_iter()
            .filter(|&(count, _)| count > 0)
            .map(|(count, outcome)| format!("{count} {outcome}"))
            .collect();
            counted.extend(errors(&self.beside));
            let counted = (!self.failures.is_empty()).then(|| counted.join(", "));
            let written = self
                .out
                .write_all(rerun.lines(counted.as_deref()).as_bytes());
            self.flushed(written)?;
        }
        Ok(code)
    }

    /// Writes the command that the tester typed, and its seed, where no count
    /// and no file of the failures come.
    ///
    /// # Errors
    ///
    /// When `out` refuses a write or a flush.
    pub fn rerun_typed(&mut self, rerun: &Rerun<'_>) -> Result<(), Refused> {
        let written = self.out.write_all(rerun.lines(None).as_bytes());
        self.flushed(written)
    }
}

/// How many errors of each kind `tally` counts, in the words of the count.
fn errors(tally: &Tally) -> Vec<String> {
    [
        (tally.project_errors, "project error"),
        (tally.internal_errors, "internal error"),
    ]
    .into_iter()
    .filter(|&(count, _)| count > 0)
    .map(|(count, error)| format!("{count} {error}{}", plural(count)))
    .collect()
}

/// The count of the run. It names every field of `Tally`, so that a new field
/// fails the build here until the count says where it goes.
fn count_line(tally: &Tally) -> String {
    let &Tally {
        passed,
        failed,
        raised,
        known_failures,
        skipped,
        timed_out,
        interrupted,
        blocked,
        unreached,
        project_errors: _,
        internal_errors: _,
        // A refused write stops the run, so the count never prints it.
        invocation_errors: _,
        suppressed,
    } = tally;
    let cases = tally.cases();
    let known = format!("known failure{}", plural(known_failures));
    let outcomes: Vec<String> = [
        (passed, "passed"),
        (skipped, "skipped"),
        (failed, "failed"),
        (raised, "raised"),
        (known_failures, known.as_str()),
        (timed_out, "timed out"),
        (interrupted, "interrupted"),
        (blocked, "blocked"),
        (unreached, "unreached"),
    ]
    .into_iter()
    .filter(|&(count, _)| count > 0)
    .map(|(count, outcome)| format!("{count} {outcome}"))
    .collect();
    let mut line = format!("{cases} case{}", plural(cases));
    let suppressed: Vec<String> = (suppressed > 0)
        .then(|| format!("{suppressed} suppressed"))
        .into_iter()
        .collect();
    for (mark, columns) in [(':', outcomes), (';', errors(tally)), (';', suppressed)] {
        if !columns.is_empty() {
            line.push(mark);
            line.push(' ');
            line.push_str(&columns.join(", "));
        }
    }
    line
}

/// The exit code of the run. It names every field of `Tally`, so that a new
/// field fails the build here until the code says what it weighs.
const fn exit_code(tally: &Tally) -> u8 {
    let &Tally {
        passed,
        failed,
        raised,
        timed_out,
        project_errors,
        internal_errors,
        invocation_errors,
        known_failures,
        // A run with an interrupted or an unreached test dies by the signal at
        // exit, whatever its code.
        interrupted: _,
        unreached: _,
        // A blocked test comes with an error, and the error weighs.
        blocked: _,
        // A suppressed verdict changes no exit code.
        suppressed: _,
        // A skipped case ran nothing, so a run of skipped cases alone exits 2.
        skipped: _,
    } = tally;
    if internal_errors > 0 {
        125
    } else if invocation_errors > 0 {
        3
    } else if failed > 0 {
        1
    } else if raised > 0 || timed_out > 0 || project_errors > 0 {
        4
    } else if passed == 0 && known_failures == 0 {
        2
    } else {
        0
    }
}

/// Each character that Python's `str.splitlines` reads as a line break.
/// <https://docs.python.org/3.12/library/stdtypes.html#str.splitlines>
const BREAKS: [char; 10] = [
    '\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}', '\u{2029}',
];

fn one_line(text: &str) -> String {
    let joined = text
        .split(BREAKS)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut line = String::with_capacity(joined.len());
    for character in joined.chars() {
        match character {
            '\t' => line.push_str("\\t"),
            control if control.is_control() => {
                let _ = write!(line, "\\x{:02x}", u32::from(control));
            }
            other => line.push(other),
        }
    }
    line
}

const fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;
    use purba_errors::{Quote, Shown};

    /// The text of a load that wrote none.
    const NOTHING: Option<io::Empty> = None;

    /// The quote of `assert`, with the expected value and the reading that
    /// `shown` names.
    fn quote(assert: &str, shown: Option<(&str, &str)>) -> Quote {
        Quote {
            assert: assert.to_owned(),
            shown: shown.map(|(expected, reading)| Shown::Values {
                expected: expected.to_owned(),
                reading: reading.to_owned(),
                why: None,
            }),
        }
    }

    fn project(text: &str) -> Error {
        Error::project(text.to_owned())
    }

    /// A run with no argument in which no code of a test module ran.
    const NO_SEED: Rerun<'static> = Rerun {
        file: Some(".purba/failed.q"),
        typed: "",
        seed: None,
    };

    /// The internal error that `catch` gives for a panic of `message`, which
    /// names `part`.
    fn internal(part: &str, message: &str) -> Error {
        purba_errors::catch(part, || -> Result<(), Error> { panic!("{message}") })
            .expect_err("a panic gives an error")
    }

    /// Reports each test beside its outcome, or beside a project error of that
    /// text. An outcome goes through `add`, which takes its kind, and an error
    /// through `line`.
    fn report_of<'a>(results: &[(&'a str, Result<&'a Kind, &'a str>)]) -> (String, u8) {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        for (test, result) in results {
            match result {
                Ok(kind) => report.add(test, Ok(*kind)),
                Err(text) => report.line(test, &Err(project(text))),
            }
            .expect("a Vec takes every write");
        }
        let code = report.finish().expect("a Vec takes every write");
        (
            String::from_utf8(out).expect("reporting writes UTF-8"),
            code,
        )
    }

    /// Holds what it takes until a flush, and then shows it in `seen`.
    struct Flushed {
        pending: Vec<u8>,
        seen: Rc<RefCell<String>>,
    }

    impl Write for Flushed {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.pending.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            let text =
                String::from_utf8(self.pending.split_off(0)).expect("reporting writes UTF-8");
            self.seen.borrow_mut().push_str(&text);
            Ok(())
        }
    }

    /// Takes each write until it holds one whole line, then refuses.
    #[derive(Default)]
    struct RefusesSecondLine(Vec<u8>);

    impl Write for RefusesSecondLine {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.0.contains(&b'\n') {
                return Err(io::Error::other("refused"));
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn each_line_is_flushed_before_the_next_test() {
        let raised = Kind::Raised {
            exception: "KeyError: 'k'".to_owned(),
            whence: None,
        };
        let seen = Rc::new(RefCell::new(String::new()));
        let mut report = Report::new(Flushed {
            pending: Vec::new(),
            seen: Rc::clone(&seen),
        });
        report
            .add(&"test_a.py::test_one", Ok(&Kind::Passed))
            .expect("the writer takes every write");
        assert_eq!(
            *seen.borrow(),
            "test_a.py::test_one passed\n",
            "the first line is flushed before the second test"
        );
        report
            .add(&"test_a.py::test_two", Ok(&raised))
            .expect("the writer takes every write");
        assert_eq!(
            *seen.borrow(),
            "test_a.py::test_one passed\n\
             test_a.py::test_two raised: KeyError: 'k'\n",
            "the second line is flushed too, and no count yet"
        );
        let code = report.finish().expect("the writer takes every write");
        assert_eq!(
            *seen.borrow(),
            "test_a.py::test_one passed\n\
             test_a.py::test_two raised: KeyError: 'k'\n\
             2 cases: 1 passed, 1 raised\n",
            "the count is flushed when the run finishes"
        );
        assert_eq!(code, 4, "a raised case exits 4");
    }

    #[test]
    fn a_refused_write_is_the_error_of_its_line_with_the_code_3() {
        let mut report = Report::new(RefusesSecondLine::default());
        report
            .add(&"test_a.py::test_one", Ok(&Kind::Passed))
            .expect("the writer takes the first line");
        let refused = report
            .add(&"test_a.py::test_two", Ok(&Kind::Passed))
            .expect_err("the writer refuses the second line");
        assert_eq!(
            (refused.error.to_string(), refused.code),
            ("refused".to_owned(), 3),
            "the writer's own error, and 3 for a run that met no internal error"
        );
    }

    #[test]
    fn a_refused_count_is_the_error_of_finish() {
        let mut report = Report::new(RefusesSecondLine::default());
        report
            .add(&"test_a.py::test_one", Ok(&Kind::Passed))
            .expect("the writer takes the first line");
        let refused = report.finish().expect_err("the writer refuses the count");
        assert_eq!(
            (refused.error.to_string(), refused.code),
            ("refused".to_owned(), 3),
            "the writer's own error, and 3"
        );
    }

    /// Takes each write, except the first write after one whole line.
    #[derive(Default)]
    struct RefusesOnlySecondLine {
        taken: Vec<u8>,
        refused: bool,
    }

    impl Write for RefusesOnlySecondLine {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if !self.refused && self.taken.contains(&b'\n') {
                self.refused = true;
                return Err(io::Error::other("refused"));
            }
            self.taken.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_stopped_module_writes_nothing_after_a_refused_line() {
        for (threads, second) in [
            (
                vec![project(
                    "thread L raised ZeroDivisionError: division by zero",
                )],
                "the thread's line",
            ),
            (Vec::new(), "the first blocked line"),
        ] {
            let mut out = RefusesOnlySecondLine::default();
            let refused = Report::new(&mut out)
                .stopped(
                    &"test_b.py",
                    &project("ValueError: x"),
                    &threads,
                    NOTHING,
                    &["test_b.py::test_one", "test_b.py::test_two"],
                )
                .expect_err("the writer refuses the second line");
            assert_eq!(
                (
                    String::from_utf8(out.taken).expect("reporting writes UTF-8"),
                    refused.code
                ),
                ("test_b.py project error: ValueError: x\n".to_owned(), 3),
                "the writer refuses {second}, and takes no line after it, though it would; \
                 3 for a run with no internal error"
            );
        }
    }

    #[test]
    fn a_case_writes_nothing_after_a_refused_line() {
        let notices = ["notice 1".to_owned(), "notice 2".to_owned()];
        let selected = [warning("computed-expected", "selected 1", "reason s1")];
        let executed = [
            warning("iterator-read", "executed 1", "reason e1"),
            warning("iterator-read", "executed 2", "reason e2"),
        ];
        for (notices, selected, executed, second) in [
            (&notices[..], &[][..], &[][..], "the first notice"),
            (
                &[][..],
                &selected[..],
                &executed[..1],
                "the warning of selection",
            ),
            (
                &[][..],
                &[][..],
                &executed[..],
                "the first warning of execution",
            ),
        ] {
            let mut out = RefusesOnlySecondLine::default();
            let refused = Report::new(&mut out)
                .case(
                    &"t.py::test_one",
                    &Err(project("NameError: x")),
                    notices,
                    selected,
                    executed,
                )
                .expect_err("the writer refuses the second line");
            assert_eq!(
                (
                    String::from_utf8(out.taken).expect("reporting writes UTF-8"),
                    refused.code
                ),
                ("t.py::test_one project error: NameError: x\n".to_owned(), 3),
                "the writer refuses {second}, and takes no line after it, though it would; \
                 3 for a run with no internal error"
            );
        }
    }

    #[test]
    fn a_write_refused_after_an_internal_error_keeps_125() {
        let mut report = Report::new(RefusesSecondLine::default());
        report
            .line(
                &"test_a.py::test_one",
                &Err(internal("assertion", "PURBA_FAULT=assert")),
            )
            .expect("the writer takes the first line");
        let refused = report
            .add(&"test_a.py::test_two", Ok(&Kind::Passed))
            .expect_err("the writer refuses the second line");
        assert_eq!(
            refused.code, 125,
            "an internal error comes before the invocation error of a refused write"
        );
    }

    #[test]
    fn an_error_that_another_part_finds_prints_as_a_project_error() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .line(
                &"test_a.py::test_one",
                &Err(project(
                    "the parameter x has no default, and purba cannot see which fixture builds it",
                )),
            )
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_a.py::test_one project error: the parameter x has no default, \
             and purba cannot see which fixture builds it\n\
             1 case: 1 blocked; 1 project error\n",
            "the line of a test whose own error blocks it, and the count of both"
        );
        assert_eq!(code, 4, "an error makes the run exit 4");
    }

    #[test]
    fn a_stopped_module_prints_its_error_once_then_each_threads_then_each_test_as_blocked() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .stopped(
                &"test_b.py",
                &project("ValueError: x"),
                &[
                    project("thread L raised ZeroDivisionError: division by zero"),
                    project("thread M raised OSError: gone"),
                ],
                NOTHING,
                &["test_b.py::test_one", "test_b.py::test_two"],
            )
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_b.py project error: ValueError: x\n\
             test_b.py project error: thread L raised ZeroDivisionError: division by zero\n\
             test_b.py project error: thread M raised OSError: gone\n\
             test_b.py::test_one blocked: test_b.py did not load\n\
             test_b.py::test_two blocked: test_b.py did not load\n\
             2 cases: 2 blocked; 3 project errors\n",
            "the module's error once, then each thread's, then each test that it blocked, \
             and one error for the module, not one for each test"
        );
        assert_eq!(
            code, 4,
            "the error sets the code, and a blocked test changes nothing"
        );
    }

    /// What reporting writes, and the exit code, for a case that gave `kind`
    /// and the module's process that ended after it, as `named` says.
    fn ended_after(kind: Result<&Kind, &Error>, named: bool) -> (String, u8) {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"test_c.py::test_one", kind)
            .expect("a Vec takes every write");
        report
            .ended(
                &"test_c.py",
                &project("the module's process died by SIGKILL"),
                named,
                &["test_c.py::test_two", "test_c.py::test_three"],
            )
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        (
            String::from_utf8(out).expect("reporting writes UTF-8"),
            code,
        )
    }

    #[test]
    fn a_test_that_a_changed_stock_blocks_prints_its_words_and_counts_as_blocked() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"test_a.py::test_one", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .error(
                &"test_a.py::test_one",
                &project("[stock-left-changed] Leaky after restore at stocks.py:61")
                    .raised_in(Some("expected  []\nreading   ['a']".to_owned())),
            )
            .expect("a Vec takes every write");
        report
            .blocked(
                &"test_b.py::test_two",
                "test_a.py::test_one left Leaky changed",
            )
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_a.py::test_one passed\n\
             test_a.py::test_one project error: [stock-left-changed] Leaky after restore at \
             stocks.py:61\n    expected  []\n    reading   ['a']\n\
             test_b.py::test_two blocked: test_a.py::test_one left Leaky changed\n\
             2 cases: 1 passed, 1 blocked; 1 project error\n",
            "the blocked test prints its words, and counts no error of its own"
        );
        assert_eq!(code, 4, "the project error of the stock sets the code");
    }

    #[test]
    fn an_end_that_the_case_did_not_name_prints_once_then_each_test_left_as_blocked() {
        let (out, code) = ended_after(Ok(&Kind::Passed), false);
        assert_eq!(
            out,
            "test_c.py::test_one passed\n\
             test_c.py project error: the module's process died by SIGKILL\n\
             test_c.py::test_two blocked: the module's process died by SIGKILL\n\
             test_c.py::test_three blocked: the module's process died by SIGKILL\n\
             3 cases: 1 passed, 2 blocked; 1 project error\n",
            "the end once under the module, then each test left, blocked by that end"
        );
        assert_eq!(code, 4, "the end's error sets the code");
    }

    #[test]
    fn an_end_that_the_case_named_prints_only_each_test_left_as_blocked() {
        let end = project("the module's process died by SIGKILL");
        let (out, code) = ended_after(Err(&end), true);
        assert_eq!(
            out,
            "test_c.py::test_one project error: the module's process died by SIGKILL\n\
             test_c.py::test_two blocked: the module's process died by SIGKILL\n\
             test_c.py::test_three blocked: the module's process died by SIGKILL\n\
             3 cases: 3 blocked; 1 project error\n",
            "the case's line names the end, so no line of the module repeats it, and it \
             counts once"
        );
        assert_eq!(code, 4, "the end's error sets the code");
    }

    #[test]
    fn an_error_that_blocks_no_test_prints_under_its_test_and_keeps_the_tests_outcome() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"test_t.py::test_one", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .error(
                &"test_t.py::test_one",
                &project("thread T raised ValueError: late"),
            )
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_t.py::test_one passed\n\
             test_t.py::test_one project error: thread T raised ValueError: late\n\
             1 case: 1 passed; 1 project error\n",
            "the test's line, then the error on its own line, counted once and blocking no test"
        );
        assert_eq!(code, 4, "the project error makes the run exit 4");
    }

    #[test]
    fn a_project_error_with_a_frame_prints_the_frame_on_the_line_below() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"test_t.py::test_one", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        let raised = project("Users.restore raised OSError: database is locked")
            .raised_in(Some("raised in restore() at stocks.py:31".to_owned()));
        report
            .error(&"test_t.py::test_one", &raised)
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_t.py::test_one passed\n\
             test_t.py::test_one project error: Users.restore raised OSError: database is \
             locked\n    raised in restore() at stocks.py:31\n\
             1 case: 1 passed; 1 project error\n",
            "the frame, indented, below the line of the error, which counts once"
        );
        assert_eq!(code, 4, "the project error makes the run exit 4");
    }

    #[test]
    fn a_project_error_with_two_lines_under_it_prints_each_line_indented() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"test_t.py::test_one", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        let changed = project("[stock-left-changed] Users after restore at stocks.py:31")
            .raised_in(Some("expected  []\nreading   ['a']".to_owned()));
        report
            .error(&"test_t.py::test_one", &changed)
            .expect("a Vec takes every write");
        report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_t.py::test_one passed\n\
             test_t.py::test_one project error: [stock-left-changed] Users after restore at \
             stocks.py:31\n    expected  []\n    reading   ['a']\n\
             1 case: 1 passed; 1 project error\n",
            "each line under the error on a line of its own, indented"
        );
    }

    #[test]
    fn a_test_that_an_internal_error_stops_prints_it_and_counts_as_blocked() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        let failed = Kind::Failed {
            asserts: vec![quote("assert 1 == 2", None)],
        };
        report
            .add(&"test_a.py::test_one", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .line(
                &"test_a.py::test_two",
                &Err(internal("assertion", "PURBA_FAULT=assert")),
            )
            .expect("a Vec takes every write");
        report
            .add(&"test_a.py::test_three", Ok(&failed))
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_a.py::test_one passed\n\
             test_a.py::test_two internal error: assertion: PURBA_FAULT=assert\n\
             test_a.py::test_three failed\n\
             \x20   assert 1 == 2\n\
             3 cases: 1 passed, 1 failed, 1 blocked; 1 internal error\n",
            "the internal error in the place of its test, and the count of both"
        );
        assert_eq!(code, 125, "an internal error comes before a failed test");
    }

    #[test]
    fn a_module_that_an_internal_error_stops_prints_once_and_each_test_as_blocked() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .stopped(
                &"test_m.py",
                &internal("execution", "boom\n  at the load"),
                &[],
                NOTHING,
                &["test_m.py::test_one", "test_m.py::test_two"],
            )
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_m.py internal error: execution: boom at the load\n\
             test_m.py::test_one blocked: test_m.py did not load\n\
             test_m.py::test_two blocked: test_m.py did not load\n\
             2 cases: 2 blocked; 1 internal error\n",
            "the error once, on one line, then each test that it blocked"
        );
        assert_eq!(code, 125, "an internal error exits 125");
    }

    #[test]
    fn a_test_whose_own_error_blocks_it_prints_a_project_error_and_counts_as_blocked() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        for (test, text) in [
            (
                "test_a.py::test_generator",
                "the test is a generator, and purba does not iterate it",
            ),
            (
                "test_a.py::test_five",
                "TypeError: 'int' object is not callable",
            ),
        ] {
            report
                .line(&test, &Err(project(text)))
                .expect("a Vec takes every write");
        }
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_a.py::test_generator project error: the test is a generator, and purba does \
             not iterate it\n\
             test_a.py::test_five project error: TypeError: 'int' object is not callable\n\
             2 cases: 2 blocked; 2 project errors\n",
            "each line keeps project error, and each test counts as blocked and as an error"
        );
        assert_eq!(code, 4, "an error exits 4");
    }

    #[test]
    fn a_raised_case_prints_the_frame_of_its_raise_on_the_line_below() {
        let raised = Kind::Raised {
            exception: "ValueError: boom".to_owned(),
            whence: Some("raised inside the generator gen() at m.py:3".to_owned()),
        };

        let (printed, code) = report_of(&[("m.py::test_gen", Ok(&raised))]);

        assert_eq!(
            printed,
            "m.py::test_gen raised: ValueError: boom\n    \
             raised inside the generator gen() at m.py:3\n1 case: 1 raised\n",
            "the frame, indented, below the line of the case"
        );
        assert_eq!(code, 4, "a raised case exits 4");
    }

    #[test]
    fn a_failed_all_prints_its_heading_and_each_item_under_its_quote() {
        let failed = Kind::Failed {
            asserts: vec![Quote {
                assert: "assert all(len(c) == 2 for c in parts)".to_owned(),
                shown: Some(Shown::Items {
                    heading: "the first item that breaks  len(c) == 2".to_owned(),
                    items: vec!["[2]  len(c)  1     c  'e'".to_owned()],
                }),
            }],
        };

        let (printed, code) = report_of(&[("m.py::test_each", Ok(&failed))]);

        assert_eq!(
            printed,
            "m.py::test_each failed\n    assert all(len(c) == 2 for c in parts)\n      \
             the first item that breaks  len(c) == 2\n      [2]  len(c)  1     c  'e'\n\
             1 case: 1 failed\n",
            "the heading, then each item, under the quote"
        );
        assert_eq!(code, 1, "a failed case exits 1");
    }

    #[test]
    fn a_known_failure_prints_its_reason_and_one_that_passed_fails_the_run() {
        let known = Kind::KnownFailure {
            reason: "parser\n#487".to_owned(),
        };

        let (printed, code) = report_of(&[
            ("t.py::test_ambiguous", Ok(&known)),
            ("t.py::test_plain", Ok(&Kind::Passed)),
        ]);

        assert_eq!(
            printed,
            "t.py::test_ambiguous known failure: parser #487\n\
             t.py::test_plain passed\n\
             2 cases: 1 passed, 1 known failure\n",
            "the reason on one line, and the count names the known failure after passed"
        );
        assert_eq!(code, 0, "a known failure never fails a run");

        let (printed, code) = report_of(&[
            ("t.py::test_ambiguous", Ok(&known)),
            ("t.py::test_two", Ok(&known)),
        ]);
        assert_eq!(
            printed,
            "t.py::test_ambiguous known failure: parser #487\n\
             t.py::test_two known failure: parser #487\n\
             2 cases: 2 known failures\n",
            "the column takes an s above 1"
        );
        assert_eq!(code, 0, "a known failure counts as a case that ran");

        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"t.py::test_fixed", Ok(&Kind::KnownFailurePassed))
            .expect("a Vec takes every write");
        report
            .add(&"t.py::test_still", Ok(&known))
            .expect("a Vec takes every write");
        assert_eq!(
            report.failures(),
            ["t.py::test_fixed"],
            "a known failure that passed reruns, and a known failure does not"
        );
        let code = report
            .finish_with_rerun(&NO_SEED)
            .expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "t.py::test_fixed failed: a known failure passed, so remove its mark\n\
             t.py::test_still known failure: parser #487\n\
             2 cases: 1 failed, 1 known failure\n\
             rerun 1 failed: purba @.purba/failed.q\n",
            "a known failure that passed prints as failed, and counts as failed"
        );
        assert_eq!(code, 1, "a known failure that passed fails the run");
    }

    #[test]
    fn the_count_names_known_failures_after_raised_and_before_interrupted() {
        assert_eq!(
            count_line(&Tally {
                passed: 1,
                failed: 1,
                raised: 1,
                known_failures: 1,
                interrupted: 1,
                ..Tally::default()
            }),
            "5 cases: 1 passed, 1 failed, 1 raised, 1 known failure, 1 interrupted",
            "the known failures sit between raised and interrupted"
        );
    }

    #[test]
    fn each_case_prints_its_outcome_or_error_and_the_count() {
        let failed = Kind::Failed {
            asserts: vec![quote("assert 1 == 2", Some(("2", "1")))],
        };
        let raised = Kind::Raised {
            exception: "KeyError: 'k'".to_owned(),
            whence: None,
        };
        let (text, code) = report_of(&[
            ("test_a.py::test_one", Ok(&Kind::Passed)),
            ("test_a.py::test_two", Ok(&failed)),
            ("test_a.py::test_four", Ok(&raised)),
            ("test_c.py::test_x", Err("ValueError: boom")),
        ]);
        assert_eq!(
            text,
            "test_a.py::test_one passed\n\
             test_a.py::test_two failed\n\
             \x20   assert 1 == 2\n\
             \x20     expected  2\n\
             \x20     reading   1\n\
             test_a.py::test_four raised: KeyError: 'k'\n\
             test_c.py::test_x project error: ValueError: boom\n\
             4 cases: 1 passed, 1 failed, 1 raised, 1 blocked; 1 project error\n",
            "the lines of each case, in order, then the count"
        );
        assert_eq!(code, 1, "a failed test makes the run exit 1");
    }

    #[test]
    fn the_exit_code_names_the_worst_of_the_run() {
        let tally = |passed, failed, raised, project_errors| Tally {
            passed,
            failed,
            raised,
            skipped: 0,
            timed_out: 0,
            interrupted: 0,
            blocked: 0,
            project_errors,
            internal_errors: 0,
            invocation_errors: 0,
            unreached: 0,
            suppressed: 0,
            known_failures: 0,
        };
        assert_eq!(
            exit_code(&Tally {
                internal_errors: 1,
                invocation_errors: 1,
                ..tally(1, 1, 1, 1)
            }),
            125,
            "an internal error comes first"
        );
        assert_eq!(
            exit_code(&Tally {
                invocation_errors: 1,
                ..tally(1, 1, 1, 1)
            }),
            3,
            "then an invocation error"
        );
        assert_eq!(exit_code(&tally(1, 1, 1, 1)), 1, "then a failed test");
        assert_eq!(exit_code(&tally(1, 0, 1, 0)), 4, "then a test that raised");
        assert_eq!(exit_code(&tally(1, 0, 0, 1)), 4, "or an error");
        let timed_out = |failed| Tally {
            timed_out: 1,
            ..tally(1, failed, 0, 0)
        };
        assert_eq!(exit_code(&timed_out(0)), 4, "or a test that timed out");
        assert_eq!(exit_code(&timed_out(1)), 1, "a failed test comes first");
        assert_eq!(
            exit_code(&tally(0, 0, 0, 0)),
            2,
            "then a run in which no case passed"
        );
        assert_eq!(
            exit_code(&Tally {
                skipped: 1,
                ..tally(0, 0, 0, 0)
            }),
            2,
            "a skipped case ran nothing"
        );
        assert_eq!(exit_code(&tally(2, 0, 0, 0)), 0, "every case passed");
        let known = |raised, project_errors| Tally {
            known_failures: 1,
            ..tally(0, 0, raised, project_errors)
        };
        assert_eq!(exit_code(&known(1, 0)), 4, "a raise beside a known failure");
        assert_eq!(
            exit_code(&known(0, 1)),
            4,
            "an error beside a known failure"
        );
        assert_eq!(exit_code(&known(0, 0)), 0, "a known failure alone");
    }

    #[test]
    fn a_skipped_case_prints_its_reason_and_the_count_names_it_after_passed() {
        let skipped = Kind::Skipped {
            reason: "needs a\nPOSIX pipe".to_owned(),
        };
        let failed = Kind::Failed {
            asserts: vec![quote("assert 1 == 2", Some(("2", "1")))],
        };
        let raised = Kind::Raised {
            exception: "KeyError: 'k'".to_owned(),
            whence: None,
        };

        let (text, code) = report_of(&[
            ("t.py::test_pipe", Ok(&skipped)),
            ("t.py::test_add", Ok(&Kind::Passed)),
        ]);
        let (_, beside_failed) = report_of(&[
            ("t.py::test_pipe", Ok(&skipped)),
            ("t.py::test_add", Ok(&failed)),
        ]);
        let (_, beside_raised) = report_of(&[
            ("t.py::test_pipe", Ok(&skipped)),
            ("t.py::test_add", Ok(&raised)),
        ]);
        let (_, beside_error) = report_of(&[
            ("t.py::test_pipe", Ok(&skipped)),
            ("t.py::test_add", Err("ValueError: boom")),
        ]);

        assert_eq!(
            text,
            "t.py::test_pipe skipped: needs a POSIX pipe\n\
             t.py::test_add passed\n\
             2 cases: 1 passed, 1 skipped\n",
            "the reason on one line, then the count names the skipped case after the passed one"
        );
        assert_eq!(code, 0, "a skipped case never fails a run");
        assert_eq!(beside_failed, 1, "a failed case beside it exits 1");
        assert_eq!(beside_raised, 4, "a raised case beside it exits 4");
        assert_eq!(beside_error, 4, "a project error beside it exits 4");
    }

    #[test]
    fn a_reason_over_several_lines_prints_on_one() {
        let failed = Kind::Failed {
            asserts: vec![quote("assert (\n    total  ==  3\n)", None)],
        };
        let raised = Kind::Raised {
            exception: "ValueError: a\n  b".to_owned(),
            whence: None,
        };
        let (text, _) = report_of(&[
            ("test_a.py::test_one", Ok(&failed)),
            ("test_a.py::test_two", Err("ValueError: a \r\n\n  b")),
            ("test_a.py::test_three", Err("ValueError: a\rb")),
            ("test_a.py::test_four", Err("ValueError: boom\n")),
            ("test_a.py::test_five", Ok(&raised)),
        ]);
        assert_eq!(
            text.lines().take(6).collect::<Vec<_>>(),
            [
                "test_a.py::test_one failed",
                "    assert ( total  ==  3 )",
                "test_a.py::test_two project error: ValueError: a b",
                "test_a.py::test_three project error: ValueError: a b",
                "test_a.py::test_four project error: ValueError: boom",
                "test_a.py::test_five raised: ValueError: a b",
            ],
            "a lone \\r breaks a line too, and the ends of a reason lose their whitespace"
        );
    }

    #[test]
    fn a_reason_breaks_at_each_line_break_that_python_reads() {
        let raised = Kind::Raised {
            exception: "ValueError: a\x0bb\x0cc\u{2028}d\u{85}e".to_owned(),
            whence: None,
        };
        let (text, _) = report_of(&[
            ("test_a.py::test_one", Ok(&raised)),
            ("test_a.py::test_two", Err("a\x1cb\x1dc\x1ed\u{2029}e")),
        ]);
        assert_eq!(
            text.lines().take(2).collect::<Vec<_>>(),
            [
                "test_a.py::test_one raised: ValueError: a b c d e",
                "test_a.py::test_two project error: a b c d e",
            ],
            "each character that str.splitlines reads as a line break joins as one space"
        );
    }

    #[test]
    fn the_text_of_an_error_loses_the_whitespace_at_its_ends() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        for (test, error) in [
            ("test_a.py::test_one", project("")),
            ("test_a.py::test_two", project("  x")),
            ("test_a.py::test_three", project("\tx")),
            ("test_a.py::test_four", project("\u{a0}x")),
            ("test_a.py::test_five", internal("command", "")),
            ("test_a.py::test_six", internal("command", "  y")),
        ] {
            report
                .line(&test, &Err(error))
                .expect("a Vec takes every write");
        }
        report.finish().expect("a Vec takes every write");
        let text = String::from_utf8(out).expect("reporting writes UTF-8");
        assert_eq!(
            text.lines().take(6).collect::<Vec<_>>(),
            [
                "test_a.py::test_one project error: ",
                "test_a.py::test_two project error: x",
                "test_a.py::test_three project error: x",
                "test_a.py::test_four project error: x",
                "test_a.py::test_five internal error: command: ",
                "test_a.py::test_six internal error: command: y",
            ],
            "the text of an error loses the whitespace at its ends, and the kind keeps the \
             space before it"
        );
    }

    #[test]
    fn a_reason_escapes_each_other_control_character_as_python_writes_it() {
        let raised = Kind::Raised {
            exception: "ValueError: \x1b[32mgreen\x1b[0m\x1b[1A\x1b[2K".to_owned(),
            whence: None,
        };
        let failed = Kind::Failed {
            asserts: vec![quote("assert x ==\t\"a\x00b\"", None)],
        };
        let (text, _) = report_of(&[
            ("test_a.py::test_one", Ok(&raised)),
            ("test_a.py::test_two", Ok(&failed)),
            (
                "test_a.py::test_three",
                Err("bs\x08x bel\x07 del\x7f csi\u{9b}1A"),
            ),
        ]);
        assert_eq!(
            text.lines().take(4).collect::<Vec<_>>(),
            [
                r"test_a.py::test_one raised: ValueError: \x1b[32mgreen\x1b[0m\x1b[1A\x1b[2K",
                "test_a.py::test_two failed",
                r#"    assert x ==\t"a\x00b""#,
                r"test_a.py::test_three project error: bs\x08x bel\x07 del\x7f csi\x9b1A",
            ],
            "a tab prints as \\t, and each other control character as \\x and two hex digits"
        );
    }

    #[test]
    fn each_failed_expectation_prints_its_expected_value_and_its_reading_under_it() {
        let failed = Kind::Failed {
            asserts: vec![
                quote("assert got == []", Some(("[]", "[\n  -1,\n]"))),
                quote("assert len(got) == 0", Some(("0", "a\x00b"))),
                Quote {
                    assert: "assert rows == [1]".to_owned(),
                    shown: Some(Shown::Values {
                        expected: "[1]".to_owned(),
                        reading: "[True]".to_owned(),
                        why: Some("[0]: a bool\nis not an int".to_owned()),
                    }),
                },
                quote("the cleanup of the with at line 4 raised OSError: x", None),
            ],
        };
        let (text, code) = report_of(&[("test_a.py::test_one", Ok(&failed))]);
        assert_eq!(
            text,
            "test_a.py::test_one failed\n\
             \x20   assert got == []\n\
             \x20     expected  []\n\
             \x20     reading   [ -1, ]\n\
             \x20   assert len(got) == 0\n\
             \x20     expected  0\n\
             \x20     reading   a\\x00b\n\
             \x20   assert rows == [1]\n\
             \x20     expected  [1]\n\
             \x20     reading   [True]\n\
             \x20     why       [0]: a bool is not an int\n\
             \x20   the cleanup of the with at line 4 raised OSError: x\n\
             1 case: 1 failed\n",
            "two lines under each quote that shows a reading, each on one line, a third \
             under one that shows why, and none under a quote that shows none"
        );
        assert_eq!(code, 1, "a failed test makes the run exit 1");
    }

    #[test]
    fn an_unreached_test_prints_no_line_and_the_count_names_it_after_blocked() {
        let raised = Kind::Raised {
            exception: "KeyboardInterrupt: ".to_owned(),
            whence: None,
        };
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"test_a.py::test_one", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .line(&"test_a.py::test_two", &Err(project("NameError: x")))
            .expect("a Vec takes every write");
        report
            .add(&"test_a.py::test_three", Ok(&raised))
            .expect("a Vec takes every write");
        report.unreached();
        report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_a.py::test_one passed\n\
             test_a.py::test_two project error: NameError: x\n\
             test_a.py::test_three raised: KeyboardInterrupt:\n\
             4 cases: 1 passed, 1 raised, 1 blocked, 1 unreached; 1 project error\n",
            "the unreached test has no line, and the count names it after blocked"
        );
    }

    #[test]
    fn an_interrupted_case_prints_its_line_and_the_count_names_it() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        for (test, kind) in [
            ("test_a.py::test_one", Kind::Passed),
            ("test_a.py::test_two", Kind::Passed),
            ("test_a.py::test_three", Kind::Interrupted),
        ] {
            report
                .add(&test, Ok(&kind))
                .expect("a Vec takes every write");
        }
        report.unreached();
        report.unreached();
        report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "test_a.py::test_one passed\n\
             test_a.py::test_two passed\n\
             test_a.py::test_three interrupted\n\
             5 cases: 2 passed, 1 interrupted, 2 unreached\n",
            "the interrupted test prints its line, and the count names it before unreached"
        );
        assert_eq!(
            count_line(&Tally {
                interrupted: 1,
                blocked: 1,
                ..Tally::default()
            }),
            "2 cases: 1 interrupted, 1 blocked",
            "the count names interrupted before blocked"
        );
    }

    #[test]
    fn the_count_names_each_column_only_above_0() {
        assert_eq!(
            count_line(&Tally::default()),
            "0 cases",
            "no column is above 0"
        );
        assert_eq!(
            count_line(&Tally {
                passed: 3,
                ..Tally::default()
            }),
            "3 cases: 3 passed",
            "one column"
        );
        assert_eq!(
            count_line(&Tally {
                passed: 1,
                raised: 1,
                ..Tally::default()
            }),
            "2 cases: 1 passed, 1 raised",
            "a column at 0 between two others"
        );
    }

    #[test]
    fn the_count_names_project_errors_apart_from_internal_errors() {
        assert_eq!(
            count_line(&Tally {
                project_errors: 1,
                ..Tally::default()
            }),
            "0 cases; 1 project error",
            "an error, and no case"
        );
        assert_eq!(
            count_line(&Tally {
                passed: 1,
                blocked: 2,
                project_errors: 1,
                internal_errors: 1,
                ..Tally::default()
            }),
            "3 cases: 1 passed, 2 blocked; 1 project error, 1 internal error",
            "both kinds of error, after the tests"
        );
        assert_eq!(
            count_line(&Tally {
                blocked: 2,
                project_errors: 2,
                ..Tally::default()
            }),
            "2 cases: 2 blocked; 2 project errors",
            "a kind of error takes an s above 1"
        );
    }

    #[test]
    fn the_count_names_the_suppressed_verdicts_after_the_errors() {
        assert_eq!(
            count_line(&Tally {
                passed: 1,
                suppressed: 1,
                ..Tally::default()
            }),
            "1 case: 1 passed; 1 suppressed",
            "no error"
        );
        assert_eq!(
            count_line(&Tally {
                passed: 3,
                failed: 1,
                blocked: 1,
                project_errors: 1,
                suppressed: 5,
                ..Tally::default()
            }),
            "5 cases: 3 passed, 1 failed, 1 blocked; 1 project error; 5 suppressed",
            "after the errors, and no s above 1"
        );
    }

    #[test]
    fn each_suppressed_verdict_prints_under_its_case_and_changes_no_exit_code() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"t.py::test_round_trip", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .warned(&warning(
                "computed-expected",
                "line 10 compares to the name obj, and an expected value is a literal",
                "the payload is its own expected value",
            ))
            .expect("a Vec takes every write");
        report
            .warned(&warning(
                "assert-before-expectation",
                "line 3 asserts before the first expectation,\nand only an expectation asserts",
                "the act checks its input",
            ))
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");

        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "t.py::test_round_trip passed\n    \u{26a0} suppressed [computed-expected] \
             line 10 compares to the name obj, and an expected value is a literal\n      \
             reason: the payload is its own expected value\n    \
             \u{26a0} suppressed [assert-before-expectation] line 3 asserts before the first \
             expectation, and only an expectation asserts\n      reason: the act checks its input\n\
             1 case: 1 passed; 2 suppressed\n",
            "each verdict under its case, on one line, with its reason on the next"
        );
        assert_eq!(code, 0, "a suppressed verdict changes no exit code");
    }

    #[test]
    fn each_notice_prints_under_its_case_and_changes_no_count_or_exit_code() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"t.py::test_private", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .noticed("line 12 reads the private name\n_default_encoder")
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");

        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "t.py::test_private passed\n    \u{26a0} line 12 reads the private name \
             _default_encoder\n1 case: 1 passed\n",
            "the notice under its case, on one line, and no count of it"
        );
        assert_eq!(code, 0, "a notice changes no exit code");
    }

    fn warning(check: &str, words: &str, reason: &str) -> Warning {
        Warning {
            check: check.to_owned(),
            words: words.to_owned(),
            reason: reason.to_owned(),
        }
    }

    #[test]
    fn a_case_writes_its_line_then_each_notice_then_selections_warnings_then_executions() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        let notices = ["notice 1".to_owned(), "notice 2".to_owned()];
        let selected = [
            warning("computed-expected", "selected 1", "reason s1"),
            warning("computed-expected", "selected 2", "reason s2"),
        ];
        let executed = [
            warning("iterator-read", "executed 1", "reason e1"),
            warning("iterator-read", "executed 2", "reason e2"),
        ];
        report
            .case(
                &"t.py::test_one",
                &Err(project("NameError: x")),
                &notices,
                &selected,
                &executed,
            )
            .expect("a Vec takes every write");
        report.finish().expect("a Vec takes every write");

        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "t.py::test_one project error: NameError: x\n\
             \x20   \u{26a0} notice 1\n\
             \x20   \u{26a0} notice 2\n\
             \x20   \u{26a0} suppressed [computed-expected] selected 1\n      reason: reason s1\n\
             \x20   \u{26a0} suppressed [computed-expected] selected 2\n      reason: reason s2\n\
             \x20   \u{26a0} suppressed [iterator-read] executed 1\n      reason: reason e1\n\
             \x20   \u{26a0} suppressed [iterator-read] executed 2\n      reason: reason e2\n\
             1 case: 1 blocked; 1 project error; 4 suppressed\n",
            "the line, then each notice, then selection's warnings, then execution's, each in \
             the order given"
        );
    }

    #[test]
    fn the_line_that_reruns_the_failures_counts_them_in_the_words_of_the_count() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        let failed = Kind::Failed {
            asserts: Vec::new(),
        };
        let raised = Kind::Raised {
            exception: "KeyError: 'k'".to_owned(),
            whence: None,
        };
        report
            .add(&"t.py::test_pass", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .add(&"t.py::test_fail", Ok(&failed))
            .expect("a Vec takes every write");
        report
            .add(&"t.py::test_raise", Ok(&raised))
            .expect("a Vec takes every write");
        report
            .add(&"t.py::test_own", Err(&project("refused")))
            .expect("a Vec takes every write");
        report
            .stopped(
                &"u.py",
                &project("ValueError: x"),
                &[],
                NOTHING,
                &["u.py::test_one"],
            )
            .expect("a Vec takes every write");
        report
            .ended(
                &"v.py",
                &project("the module's process died by SIGKILL"),
                false,
                &["v.py::test_left"],
            )
            .expect("a Vec takes every write");
        assert_eq!(
            report.failures(),
            [
                "t.py::test_fail",
                "t.py::test_raise",
                "t.py::test_own",
                "u.py::test_one",
                "v.py::test_left"
            ],
            "each case that failed or raised, and each test that a case, a stopped module or an \
             ended process blocks, in the order of their lines"
        );
        let code = report
            .finish_with_rerun(&NO_SEED)
            .expect("a Vec takes every write");
        let out = String::from_utf8(out).expect("reporting writes UTF-8");
        assert_eq!(
            out.lines().rev().take(2).collect::<Vec<_>>(),
            [
                "rerun 1 failed, 1 raised, 3 blocked: purba @.purba/failed.q",
                "6 cases: 1 passed, 1 failed, 1 raised, 3 blocked; 3 project errors",
            ],
            "the line comes below the count, and names the columns of the failures in its order"
        );
        assert_eq!(
            code, 1,
            "the line changes no exit code: a failed case gives 1"
        );
    }

    #[test]
    fn the_line_that_reruns_the_failures_names_only_the_columns_above_0() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .stopped(
                &"u.py",
                &project("ValueError: x"),
                &[],
                NOTHING,
                &["u.py::test_one", "u.py::test_two"],
            )
            .expect("a Vec takes every write");
        report
            .finish_with_rerun(&NO_SEED)
            .expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out)
                .expect("reporting writes UTF-8")
                .lines()
                .last(),
            Some("rerun 2 blocked: purba @.purba/failed.q"),
            "no case failed or raised, so the line names only the blocked tests"
        );
    }

    #[test]
    fn a_run_with_no_failure_and_no_seed_prints_no_line_that_reruns_it() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"t.py::test_pass", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        report
            .add(&"t.py::test_stop", Ok(&Kind::Interrupted))
            .expect("a Vec takes every write");
        report.unreached();
        report
            .error(
                &"t.py::test_pass",
                &project("thread T raised OSError: gone"),
            )
            .expect("a Vec takes every write");
        assert!(
            report.failures().is_empty(),
            "an interrupted case, an unreached test and an error that blocks no test are no \
             failure: {:?}",
            report.failures()
        );
        report
            .finish_with_rerun(&NO_SEED)
            .expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out)
                .expect("reporting writes UTF-8")
                .lines()
                .last(),
            Some("3 cases: 1 passed, 1 interrupted, 1 unreached; 1 project error"),
            "the count is the last line"
        );
    }

    #[test]
    fn a_run_with_a_seed_names_it_in_the_command_and_below() {
        let seeded = Rerun {
            typed: "t.py",
            seed: Some(81),
            ..NO_SEED
        };
        let below = "--random-seed 81 repeats any random values of this run\n";
        assert_eq!(
            seeded.lines(Some("1 failed")),
            format!("rerun 1 failed: purba @.purba/failed.q --random-seed 81\n{below}"),
            "a file that holds the failures takes the place of what the tester typed"
        );
        assert_eq!(
            seeded.lines(None),
            format!("rerun: purba t.py --random-seed 81\n{below}"),
            "with no failure in the file, the command is the one that the tester typed"
        );
        let untyped = Rerun {
            typed: "",
            ..seeded
        };
        assert_eq!(
            untyped.lines(None),
            format!("rerun: purba --random-seed 81\n{below}"),
            "a tester who typed no query gets a command with no query"
        );
    }

    #[test]
    fn a_run_that_passes_or_skips_each_case_prints_no_seed() {
        let skipped = Kind::Skipped {
            reason: "needs a pipe".to_owned(),
        };
        for (kind, count) in [
            (Kind::Passed, "1 case: 1 passed"),
            (skipped, "1 case: 1 skipped"),
        ] {
            let mut out = Vec::new();
            let mut report = Report::new(&mut out);
            report
                .add(&"t.py::test_one", Ok(&kind))
                .expect("a Vec takes every write");
            let seeded = Rerun {
                seed: Some(81),
                ..NO_SEED
            };
            report
                .finish_with_rerun(&seeded)
                .expect("a Vec takes every write");
            assert_eq!(
                String::from_utf8(out)
                    .expect("reporting writes UTF-8")
                    .lines()
                    .last(),
                Some(count),
                "the count is the last line"
            );
        }
    }

    #[test]
    fn errors_that_block_no_test_name_their_case_once_and_count_in_the_line() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .add(&"t.py::test_pass", Ok(&Kind::Passed))
            .expect("a Vec takes every write");
        for error in ["thread A raised", "thread B raised"] {
            report
                .error_beside(&"t.py::test_pass", &"t.py::test_pass", &project(error))
                .expect("a Vec takes every write");
        }
        assert_eq!(
            report.failures(),
            ["t.py::test_pass"],
            "two errors of one case give its id once"
        );
        report
            .finish_with_rerun(&NO_SEED)
            .expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out)
                .expect("reporting writes UTF-8")
                .lines()
                .last(),
            Some("rerun 2 project errors: purba @.purba/failed.q"),
            "the line counts the errors, as the count does"
        );
    }

    #[test]
    fn finish_alone_prints_no_line_that_reruns_the_failures() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        let failed = Kind::Failed {
            asserts: Vec::new(),
        };
        report
            .add(&"t.py::test_fail", Ok(&failed))
            .expect("a Vec takes every write");
        report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "t.py::test_fail failed\n1 case: 1 failed\n",
            "a run that leaves the file as it was ends with the count"
        );
    }

    #[test]
    fn a_stop_by_an_invocation_error_exits_125_after_an_internal_error_and_3_otherwise() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        let failed = Kind::Failed {
            asserts: Vec::new(),
        };
        report
            .add(&"t.py::test_fail", Ok(&failed))
            .expect("a Vec takes every write");
        assert_eq!(
            report.stopped_code(),
            3,
            "an invocation error outweighs a failed case"
        );
        report
            .error(&"t.py", &internal("rewrite", "boom"))
            .expect("a Vec takes every write");
        assert_eq!(
            report.stopped_code(),
            125,
            "an internal error outweighs an invocation error"
        );
    }

    #[test]
    fn a_notice_of_the_run_is_its_own_line_and_counts_nothing() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .notice("root ~/p\nis the working folder")
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "\u{26a0} root ~/p is the working folder\n0 cases\n",
            "the notice on one line, unindented, then the count of nothing"
        );
        assert_eq!(
            code, 2,
            "a notice changes no exit code: a run of no test exits 2"
        );
    }

    #[test]
    fn the_line_of_the_platform_counts_its_files_and_nothing_else() {
        let mut out = Vec::new();
        let mut report = Report::new(&mut out);
        report
            .left_out("linux", 1)
            .expect("a Vec takes every write");
        report
            .left_out("macos", 2)
            .expect("a Vec takes every write");
        let code = report.finish().expect("a Vec takes every write");
        assert_eq!(
            String::from_utf8(out).expect("reporting writes UTF-8"),
            "[tool.purba.platform] leaves out 1 file on linux\n\
             [tool.purba.platform] leaves out 2 files on macos\n\
             0 cases\n",
            "each line names the system and its files, then the count of nothing"
        );
        assert_eq!(
            code, 2,
            "the line changes no exit code: a run of no test exits 2"
        );
    }
}
