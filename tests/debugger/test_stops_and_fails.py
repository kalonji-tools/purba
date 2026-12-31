def test_fails() -> None:
    print("before the stop")
    got = 1
    breakpoint()
    print("after the stop")
    assert got == 2


def test_after() -> None:
    print("held again")
    got = 1
    assert got == 2
