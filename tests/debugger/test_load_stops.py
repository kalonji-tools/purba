print("before the stop")
breakpoint()
print("after the stop")


def test_one() -> None:
    print("held")
    got = 1
    assert got == 2


def test_two() -> None:
    print("before its own stop")
    got = 1
    breakpoint()
    assert got == 1
