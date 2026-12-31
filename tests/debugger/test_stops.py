def test_quiet() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1


def test_stops() -> None:
    print("before the stop")
    got = 1
    breakpoint()
    print("after the stop")
    assert got == 1


def test_after() -> None:
    print("held again")
    got = 1
    assert got == 2
