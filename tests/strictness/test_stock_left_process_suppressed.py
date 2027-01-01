import subprocess

from purba import Fingerprints, Shared, use

STARTED: list[subprocess.Popen[bytes]] = []


# Its stop ends nothing.
class Server(Shared[str], Fingerprints[str]):
    def start(self) -> str:
        STARTED.append(subprocess.Popen(["sleep", "60"]))
        return "up"

    def stop(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return 0


# purba: suppress[stock-left-process] this case shows the departure
def test_suppressed(server: str = use(Server)) -> None:
    got = server
    assert got == "up"
