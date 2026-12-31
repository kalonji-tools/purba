import threading
from pathlib import Path

from purba import Fingerprints, Samples, use
from stocks import Server, log


# The build of the case leaves `built`, so only the build of the replay raises.
class Late(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        log("Late.sample")
        if Path("../built").exists():
            raise OSError("down in the replay")
        Path("../built").touch()
        return 1

    def discard(self, value: int, /) -> None:
        log("Late.discard")

    def fingerprint(self, value: int, /) -> object:
        return value


# A thread alive at the first expectation makes a replay read each later one.
def test_replayed(url: str = use(Server), n: int = use(Late)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = n
    assert got == 1
    assert got == 2
    assert got == 3
