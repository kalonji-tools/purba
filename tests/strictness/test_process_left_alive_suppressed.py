import subprocess

from purba import use

SERVERS = []


def server() -> int:
    SERVERS.append(subprocess.Popen(["sleep", "20"], stdout=subprocess.DEVNULL))
    return 8001


# purba: suppress[process-left-alive] this case shows the departure
def test_suppressed(port: int = use(server)) -> None:
    got = port + 1
    assert got == 8002
