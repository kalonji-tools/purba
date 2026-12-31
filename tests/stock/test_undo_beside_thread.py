import threading
from pathlib import Path

from purba import Fingerprints, Samples, use
from stocks import Held, log


def boom() -> None:
    raise ValueError("boom")


# Its discard raises from its second undo on, which is the undo of the first
# replay.
class Once(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        log("Once.sample")
        return "once"

    def discard(self, value: str, /) -> None:
        log("Once.discard")
        done = Path("../discarded")
        if done.exists():
            raise OSError("still open")
        done.touch()

    def fingerprint(self, value: str, /) -> object:
        return value


# In each case, a thread raises. Another one is alive at the first expectation,
# so a replay would read each later expectation.
def test_undo_first(held: str = use(Held)) -> None:
    raising = threading.Thread(target=boom, name="T")
    raising.start()
    raising.join()
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(held)
    assert got == 4
    assert got > 3


def test_thread_first(once: str = use(Once)) -> None:
    raising = threading.Thread(target=boom, name="T")
    raising.start()
    raising.join()
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(once)
    assert got == 4
    assert got > 3
    assert got < 5
