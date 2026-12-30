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


def test_takes(port: int = use(Server)) -> None:
    got = port + 1
    assert got == 8002
