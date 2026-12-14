import os

from purba import case, skip_if, use


def boom() -> int:
    raise ConnectionError("a fixture ran")


@skip_if(os.name == "posix", "needs a POSIX pipe")
def test_off(n: int, want: int) -> None:
    got = n + 1
    assert got == want


one = case(test_off, n=1, want=2)
two = case(test_off, n=2, want=3)
# A case that skip_if switched off builds no input, so boom never runs.
built = case(test_off, n=use(boom), want=2)


# purba: tag[slow]
def test_tagged(n: int, want: int) -> None:
    got = n * 2
    assert got == want


small = case(test_tagged, n=1, want=2)
big = case(test_tagged, n=3, want=6)


def test_plain() -> None:
    got = 1 + 1
    assert got == 2
