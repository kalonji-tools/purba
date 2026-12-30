import subprocess

from purba import use

SERVERS = []


def server() -> int:
    SERVERS.append(subprocess.Popen(["sleep", "20"], stdout=subprocess.DEVNULL))
    return 8001


def test_refused(port: int = use(server)) -> None:
    got = port + 1
    assert got == 8002
