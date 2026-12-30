from daemons import start, stop

STOPPED = stop(start())


def test_stops() -> None:
    got = STOPPED
    assert got is True
