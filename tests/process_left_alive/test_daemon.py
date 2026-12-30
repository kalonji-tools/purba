from daemons import start, stop


def test_stops() -> None:
    stopped = stop(start())
    assert stopped is True
