mod ended;
mod hand_common;

use std::ops::ControlFlow;

use purba_execution::Handed;

/// What `hand` hands on, as data a test can compare.
#[derive(Debug, PartialEq)]
enum Seen {
    Test(&'static str),
    Unreached(&'static str),
    Ended(Vec<&'static str>),
    Other,
}

// purba's signal handler keeps the first signal for the life of the process.
// So the one signal of this binary lives in this one test.
#[test]
fn an_interrupt_beats_the_end_of_the_modules_process_for_each_test_left() {
    purba_execution::set_hooks().expect("purba's signal handler takes SIGINT");
    let mut seen = Vec::new();
    let flow: ControlFlow<()> = hand_common::hand(vec![ended::ended()], |handed| {
        seen.push(match handed {
            Handed::Wrote(_) | Handed::LoadWrote { .. } => {
                return std::ops::ControlFlow::Continue(());
            }
            Handed::Test(test, ..) => {
                if test.0 == "test_one" {
                    // SAFETY: `raise` takes a signal number.
                    let raised = unsafe { libc::raise(libc::SIGINT) };
                    assert_eq!(raised, 0, "the test's thread raises SIGINT");
                }
                Seen::Test(test.0)
            }
            Handed::Unreached(test) => Seen::Unreached(test.0),
            Handed::Ended { tests, .. } => Seen::Ended(tests.iter().map(|test| test.0).collect()),
            Handed::Stopped { .. }
            | Handed::TestLine(..)
            | Handed::ModuleLine(..)
            | Handed::Blocked(..) => Seen::Other,
        });
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()), "nothing breaks");
    assert_eq!(
        seen,
        [
            Seen::Test("test_one"),
            Seen::Unreached("test_two"),
            Seen::Unreached("test_three"),
        ],
        "test_one ends the module's process, then purba takes an interrupt. Each test left \
         is unreached, and none is blocked by the end"
    );
}
