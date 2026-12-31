//! A signal in a load interrupts it, and a module's own signal handler lives only for its load.

mod hand_common;

use std::ops::ControlFlow;

use hand_common::module;
use purba_errors::Kind;
use purba_execution::Handed;

/// A module whose load takes SIGINT, and whose test holds when purba put its
/// own signal handler back after the load.
const TEST_LOAD_HANDLER: &str = "import signal\n\n\
    signal.signal(signal.SIGINT, lambda signum, frame: None)\n\n\
    def test_handler():\n    \
    assert type(signal.getsignal(signal.SIGINT)).__name__ == 'SignalHandler'\n";

const TEST_LOAD_SIGNAL: &str = "import signal\n\ntry:\n    signal.raise_signal(signal.SIGINT)\n\
    except KeyboardInterrupt:\n    pass\n\n\
    def test_one():\n    assert True\n";

/// What `hand` gave for a test: its outcome or its error, or `None` for a test
/// that no call reached, then whether purba kept a signal.
type Step = (Option<Result<Kind, String>>, bool);

// purba's signal handler keeps the first signal for the life of the process.
// So the one signal of this binary lives in this one test.
#[test]
fn a_signal_in_a_load_interrupts_it_and_a_modules_signal_handler_lives_only_for_its_load() {
    let modules = vec![
        module("test_load_handler.py", TEST_LOAD_HANDLER, &["test_handler"]),
        module("test_load_signal.py", TEST_LOAD_SIGNAL, &["test_one"]),
    ];
    purba_execution::set_hooks().expect("purba's signal handler takes SIGINT");
    let mut steps: Vec<Step> = Vec::new();
    let flow: ControlFlow<()> = hand_common::hand(modules, |handed| {
        let gave = match handed {
            Handed::Wrote(_) | Handed::LoadWrote { .. } => {
                return std::ops::ControlFlow::Continue(());
            }
            Handed::Test(_, result, _) => Some(
                result
                    .map(|outcome| outcome.kind().clone())
                    .map_err(|error| error.to_string()),
            ),
            Handed::Unreached(_) => None,
            Handed::Stopped { error, .. } | Handed::Ended { error, .. } => {
                Some(Err(error.to_string()))
            }
            Handed::TestLine(_, error) | Handed::ModuleLine(_, error) => {
                panic!("no line comes beside an outcome: {error}")
            }
            Handed::Blocked(_, words) => panic!("no stock blocks a test: {words}"),
        };
        steps.push((gave, purba_execution::interrupted()));
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()), "nothing breaks");
    assert_eq!(
        steps,
        [(Some(Ok(Kind::Passed)), false), (None, true)],
        "purba puts its own signal handler back when the load of a module that took SIGINT \
         returns. A signal in a load gives no error, purba keeps it, and no test of the \
         module runs."
    );
}
