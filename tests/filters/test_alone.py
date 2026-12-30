import threading

from library import turn_into_raises, warn_now
from purba import Fingerprints, Samples, use


def thread_alive() -> int:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    return 1


# purba: suppress[unexpected-warning] the library warns
def test_a_fork_reads_alone() -> None:
    got = turn_into_raises()
    assert got == 1
    assert warn_now() == 1


# A fork keeps only the thread that called it, so a replay reads the last expectation.
# purba: suppress[unexpected-warning] the library warns
def test_a_replay_reads_alone() -> None:
    got = turn_into_raises() + thread_alive()
    assert got == 2
    assert warn_now() == 1


class Loud(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return turn_into_raises()

    def discard(self, value: int, /) -> None:
        warn_now()

    def fingerprint(self, value: int, /) -> object:
        return value


# purba: suppress[unexpected-warning] the library warns
def test_a_replay_builds_and_undoes(n: int = use(Loud)) -> None:
    got = n + warn_now() + thread_alive()
    assert got == 3
    assert turn_into_raises() == 1
