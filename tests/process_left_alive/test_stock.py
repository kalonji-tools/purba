import threading

from processes import LEFT, leave
from purba import Fingerprints, Samples, use


class Server(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        leave("sleep", "20")
        return 8001

    def discard(self, value: int, /) -> None:
        process = LEFT.pop()
        process.terminate()
        process.wait()

    def fingerprint(self, value: int, /) -> object:
        return value


# A thread alive at the first expectation makes a replay read the second one.
def test_takes(port: int = use(Server)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = port + 1
    assert got == 8002
    assert got > 8000
