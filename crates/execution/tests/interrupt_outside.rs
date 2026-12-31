//! purba's signal handler keeps a signal that lands outside a call, and raises nothing.

#![expect(
    clippy::disallowed_methods,
    reason = "the test runs Python in purba's own process, with no run"
)]

use purba_execution::Purba;
use pyo3::Python;

// purba's signal handler keeps the first signal for the life of the process,
// and a second signal ends the process. So this test lives alone in its
// binary.
#[test]
fn purbas_signal_handler_keeps_a_signal_outside_a_call_and_raises_nothing() {
    // No module loads, so no path reads the root or the folder of the run.
    let nowhere = std::path::Path::new("");
    let (outside, kept) = purba_execution::attach(
        nowhere,
        nowhere,
        Vec::new(),
        81,
        purba_config::Seconds::new(60),
        |_: &Purba<'_>| {
            purba_execution::set_hooks().expect("purba's signal handler takes SIGINT");
            let outside = Python::attach(|py| {
                py.run(
                    c"import signal\nsignal.raise_signal(signal.SIGINT)",
                    None,
                    None,
                )
            })
            .map_err(|error| error.to_string());
            (outside, purba_execution::interrupted())
        },
    );
    assert_eq!(
        (outside, kept),
        (Ok(()), true),
        "purba keeps a signal outside a call, and raises nothing there"
    );
}
