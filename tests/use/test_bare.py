from purba import use


def stop() -> int:
    raise KeyboardInterrupt


def test_stopped(n: int = use(stop)) -> None:
    got = n
    assert got == 1


def test_other() -> None:
    total = 1
    assert total == 1
