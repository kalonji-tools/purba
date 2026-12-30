mod hand_common;

use std::ops::ControlFlow;

use hand_common::module;
use purba_errors::Kind;
use purba_execution::Handed;

/// A module that leaves a thread alive, so each replay loads it again. The
/// load of the replay ignores SIGINT, sends one to purba, and raises.
fn source(ran: &str, purba: u32) -> String {
    format!(
        "import os\nimport signal\nimport threading\nfrom pathlib import Path\n\n\
         threading.Thread(target=threading.Event().wait, daemon=True).start()\n\
         if Path({ran:?}).exists():\n    \
         signal.signal(signal.SIGINT, signal.SIG_IGN)\n    \
         os.kill({purba}, signal.SIGINT)\n    \
         raise ValueError(\"the load of the replay\")\n\n\
         def test_one():\n    \
         Path({ran:?}).touch()\n    \
         assert 1 == 1\n    \
         assert 2 == 2\n"
    )
}

// purba's signal handler keeps the first signal for the life of the process.
// So the one signal of this binary lives in this one test.
#[test]
fn an_error_of_a_replay_beats_a_sigint_that_arrives_in_it() {
    purba_execution::set_hooks().expect("purba's signal handler takes SIGINT");
    let ran = std::env::temp_dir().join(format!("purba-replay-error-{}", std::process::id()));
    std::fs::remove_file(&ran).ok();
    let path = ran.to_str().expect("the marker's path is text");
    let module = module(
        "test_replay_error.py",
        &source(path, std::process::id()),
        &["test_one"],
    );
    let mut seen: Vec<Result<Kind, String>> = Vec::new();
    let _: ControlFlow<()> = hand_common::hand(vec![module], |handed| {
        if let Handed::Test(_, result, _) = handed {
            seen.push(
                result
                    .map(|outcome| outcome.kind().clone())
                    .map_err(|err| err.to_string()),
            );
        }
        ControlFlow::Continue(())
    });
    std::fs::remove_file(&ran).ok();
    assert_eq!(
        (seen, purba_execution::interrupted()),
        (
            vec![Err("ValueError: the load of the replay".to_owned())],
            true
        ),
        "the error of the replay is the line of the case, though purba keeps the SIGINT"
    );
}
