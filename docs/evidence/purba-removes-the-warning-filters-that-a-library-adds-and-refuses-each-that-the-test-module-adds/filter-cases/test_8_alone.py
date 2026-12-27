"""Later expectations that a fork, or a replay, reads alone."""

import threading
import warnings

from app import matrix_after_scipy, warn_now


def quietly():
    warnings.simplefilter("ignore")
    return warn_now()


def waiting() -> threading.Event:
    """Leaves a thread alive, so a replay reads the later expectations."""
    done = threading.Event()
    threading.Thread(target=done.wait, daemon=True).start()
    return done


def test_fork_own() -> None:
    got = 1
    assert got == 1
    assert quietly() == 1


def test_replay_own() -> None:
    done = waiting()
    assert done.is_set() == False
    assert quietly() == 1


def test_fork_scipy() -> None:
    got = 1
    assert got == 1
    assert matrix_after_scipy() == [[1, 2]]


def test_replay_scipy() -> None:
    done = waiting()
    assert done.is_set() == False
    assert matrix_after_scipy() == [[1, 2]]


def test_replay_and_nothing_warns() -> None:
    import hides

    done = waiting()
    assert done.is_set() == False
    assert hides.__name__ == "hides"
