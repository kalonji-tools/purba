from processes import leave
from purba import use


def servers() -> int:
    leave("sleep", "20")
    leave("sleep", "20")
    return 2


def test_takes(count: int = use(servers)) -> None:
    got = count + 1
    assert got == 3
