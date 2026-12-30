//! A signal that waits as a load starts stops that load.

mod hand_common;

use std::ffi::CString;
use std::ops::ControlFlow;

use purba_execution::Handed;
use pyo3::Python;

/// Makes the zygote's last call of Python before its load send SIGINT, by C's
/// `raise`, in place of `atexit._clear`. The call runs no line of Python.
/// Python's own C handler only marks the signal for later. So purba's signal
/// handler runs at the next line of Python, which is inside the load's window.
const SIGINT_BEFORE_LOAD: &str = "import atexit\nimport ctypes\nimport functools\n\n\
    atexit._clear = functools.partial(ctypes.CDLL(None)['raise'], 2)\n";

// purba's signal handler keeps the first signal for the life of the process.
// So the one signal of this binary lives in this one test.
#[test]
fn a_sigint_that_waits_as_a_load_starts_stops_the_load_and_no_line_of_the_module_runs() {
    let marker = std::env::temp_dir().join(format!("purba-waiting-{}", std::process::id()));
    let module = hand_common::module(
        "test_waiting.py",
        &format!("open({marker:?}, 'w').close()\n\ndef test_one():\n    assert True\n"),
        &["test_one"],
    );
    purba_execution::set_hooks().expect("purba's signal handler takes SIGINT");
    Python::attach(|py| {
        let code = CString::new(SIGINT_BEFORE_LOAD).expect("the code holds no NUL");
        py.run(&code, None, None)
            .expect("the zygote's last call before its load sends SIGINT");
    });
    let mut unreached = Vec::new();
    let flow: ControlFlow<()> = hand_common::hand(vec![module], |handed| {
        let Handed::Unreached(test) = handed else {
            panic!("the load gives no error, and no test runs after it");
        };
        unreached.push((test.0, purba_execution::interrupted()));
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()), "nothing breaks");
    let ran = marker.exists();
    if ran {
        std::fs::remove_file(&marker).expect("the marker goes");
    }
    assert_eq!(
        (unreached, ran),
        (vec![("test_one", true)], false),
        "a SIGINT that waits as a load starts stops the load before the module's first line, \
         gives no error, and purba keeps it"
    );
}
