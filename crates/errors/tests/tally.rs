use purba_errors::{Error, ErrorKind, Kind, Quote, Tally};

/// The internal error that `catch` gives for a panic, which names `part`.
fn internal(part: &str) -> Error {
    purba_errors::catch(part, || -> Result<(), Error> { panic!("boom") })
        .expect_err("a panic gives an error")
}

#[test]
fn a_tally_adds_each_kind_and_each_error_by_its_kind() {
    let failed = Kind::Failed {
        asserts: vec![Quote {
            assert: "assert 1 == 2".to_owned(),
            shown: None,
        }],
    };
    let raised = Kind::Raised {
        exception: "ValueError: boom".to_owned(),
        whence: None,
    };
    let skipped = Kind::Skipped {
        reason: "needs a POSIX pipe".to_owned(),
    };
    let timed_out = Kind::TimedOut {
        limit: 60,
        killed: false,
        rows: None,
    };
    let project = Error::project("TypeError: 'int' object is not callable".to_owned());
    let internal = internal("execution");
    let mut tally = Tally::default();
    for result in [
        Ok(&Kind::Passed),
        Ok(&failed),
        Ok(&raised),
        Ok(&skipped),
        Ok(&timed_out),
        Ok(&Kind::Interrupted),
        Err(&project),
        Err(&internal),
    ] {
        tally.add(result);
    }
    assert_eq!(
        tally,
        Tally {
            passed: 1,
            failed: 1,
            raised: 1,
            skipped: 1,
            timed_out: 1,
            interrupted: 1,
            blocked: 2,
            project_errors: 1,
            internal_errors: 1,
            invocation_errors: 0,
            unreached: 0,
            suppressed: 0,
            known_failures: 0,
        },
        "one of each kind, and a test whose own error blocks it counts as blocked \
         and as one error of that error's kind"
    );
}

#[test]
fn a_tally_counts_an_error_that_blocks_no_test_by_its_kind_and_apart_from_its_tests() {
    let mut tally = Tally::default();
    tally.add_error(&Error::project("ValueError: x".to_owned()));
    tally.add_blocked();
    tally.add_blocked();
    tally.add_error(&internal("execution"));
    assert_eq!(
        tally,
        Tally {
            blocked: 2,
            project_errors: 1,
            internal_errors: 1,
            ..Tally::default()
        },
        "each module's error counts once by its kind, and each of the two tests as blocked"
    );
}

#[test]
fn a_tally_notes_a_refused_write_as_an_invocation_error() {
    let mut tally = Tally::default();
    tally.add_invocation_error();
    assert_eq!(
        tally,
        Tally {
            invocation_errors: 1,
            ..Tally::default()
        },
        "a refused write counts no test"
    );
}

#[test]
fn an_error_says_its_kind() {
    let project = Error::project("ValueError: x".to_owned());
    assert_eq!(
        (project.kind(), project.to_string()),
        (ErrorKind::Project, "ValueError: x".to_owned()),
        "a project error built from text prints that text"
    );
    let internal = internal("command");
    assert_eq!(
        (internal.kind(), internal.to_string()),
        (ErrorKind::Internal { part: "command" }, "boom".to_owned()),
        "an internal error names its part, and prints its message"
    );
}

#[test]
fn an_error_gives_its_line() {
    assert_eq!(
        [
            Error::project("ValueError: x\ny".to_owned()).line(),
            internal("command").line(),
        ],
        [
            "project error: ValueError: x\ny",
            "internal error: command: boom"
        ],
        "a project error gives its kind and its text, with each break kept, and an internal \
         error gives its kind, its part and its message"
    );
}

#[test]
fn a_tally_counts_an_unreached_test_apart_from_each_outcome() {
    let mut tally = Tally::default();
    tally.add(Ok(&Kind::Passed));
    tally.add_unreached();
    tally.add_unreached();
    assert_eq!(
        tally,
        Tally {
            passed: 1,
            unreached: 2,
            ..Tally::default()
        },
        "one passed test, and two that the run never reached"
    );
}

#[test]
fn a_tally_counts_its_cases_and_no_error_or_suppression() {
    // Each counter holds its own power of two, so the sum names each counter
    // that it took.
    let tally = Tally {
        passed: 1,
        failed: 2,
        raised: 4,
        interrupted: 8,
        blocked: 16,
        unreached: 32,
        project_errors: 64,
        internal_errors: 128,
        invocation_errors: 256,
        suppressed: 512,
        known_failures: 1024,
        skipped: 2048,
        timed_out: 4096,
    };
    assert_eq!(
        tally.cases(),
        7231,
        "a case passed, failed, raised, is a known failure, is skipped, timed out, is \
         interrupted, is blocked or is unreached; an error and a suppression are no case"
    );
}

#[test]
fn a_known_failure_counts_apart_and_one_that_passed_counts_as_failed() {
    let mut tally = Tally::default();
    tally.add(Ok(&Kind::KnownFailure {
        reason: "parser #487".to_owned(),
    }));
    tally.add(Ok(&Kind::KnownFailure {
        reason: "parser #488".to_owned(),
    }));
    tally.add(Ok(&Kind::KnownFailurePassed));
    assert_eq!(
        tally,
        Tally {
            known_failures: 2,
            failed: 1,
            ..Tally::default()
        },
        "a known failure counts as one, and a known failure whose case passed fails"
    );
}
