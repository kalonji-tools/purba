from processes import leave
from purba import use


def server() -> int:
    leave("sleep", "20")
    return 8001


def test_passes(port: int = use(server)) -> None:
    got = port + 1
    assert got == 8002


def test_fails(port: int = use(server)) -> None:
    got = port + 1
    assert got == 8001


def test_later() -> None:
    got = 1 + 1
    assert got == 2
