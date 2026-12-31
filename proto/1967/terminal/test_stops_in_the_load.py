import pdb

print("the load says this")
breakpoint()
print("the load goes on")


def test_one() -> None:
    print("held")
    got = 1
    assert got == 2


def test_two() -> None:
    print("before the stop")
    got = 1
    pdb.set_trace()
    assert got == 1
