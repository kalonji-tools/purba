from kept import Sized
from purba import case, use


# purba: suppress[stock-parameter-set] each case sizes its own stock
def test_case(size: int, want: int) -> None:
    got = size
    assert got == want


small = case(test_case, size=use(Sized, size=2), want=2)
big = case(test_case, size=use(Sized, size=3), want=3)


# purba: suppress[stock-parameter-set] nothing sets the size of this stock
def test_plain(size: int = use(Sized)) -> None:
    got = size
    assert got == 1
