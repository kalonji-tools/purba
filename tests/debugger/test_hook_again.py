# The thread that waits makes a replay read each later expectation.
import threading

import hook


def count() -> int:
    breakpoint()
    return 3


def test_alone() -> None:
    hook.use_note()
    assert count() == 3
    assert count() == 3


def test_replays() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    hook.use_note()
    assert count() == 3
    assert count() == 3
