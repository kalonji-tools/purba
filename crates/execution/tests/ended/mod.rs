//! The module whose first test ends the module's process. `hand.rs` checks
//! that end, and `hand_interrupt_ended.rs` interrupts purba after it.

use crate::hand_common::{Named, WithTests, module};

/// `test_one` ends the module's process, and leaves `test_two` and
/// `test_three`.
pub fn ended() -> WithTests<Named> {
    module(
        "test_ended.py",
        "import os\nimport signal\n\n\
         def test_one():\n    os.kill(os.getppid(), signal.SIGKILL)\n    assert True\n\n\
         def test_two():\n    assert True\n\n\
         def test_three():\n    assert True\n",
        &["test_one", "test_two", "test_three"],
    )
}
