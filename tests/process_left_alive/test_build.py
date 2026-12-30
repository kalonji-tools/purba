from processes import leave
from purba import use


def server() -> int:
    leave("sleep", "20")
    return 8001


def client() -> int:
    raise ConnectionError("refused")


def test_takes(port: int = use(server), sent: int = use(client)) -> None:
    got = port + sent
    assert got == 8002
