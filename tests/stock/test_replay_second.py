import threading
from pathlib import Path

from purba import Fingerprints, Samples, use
from stocks import log


# Its sample raises at its third call, which is the build of the second replay.
class Third(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        log("Third.sample")
        built = Path("../built")
        calls = len(built.read_text()) if built.exists() else 0
        built.write_text("x" * (calls + 1))
        if calls == 2:
            raise OSError("down in the second replay")
        return 1

    def discard(self, value: int, /) -> None:
        log("Third.discard")

    def fingerprint(self, value: int, /) -> object:
        return value


# A thread alive at the first expectation makes a replay read each later one.
def test_second(n: int = use(Third)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = n
    assert got == 1
    assert got >= 1
    assert got > 0
