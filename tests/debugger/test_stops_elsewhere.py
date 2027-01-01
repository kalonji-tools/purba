import atexit

from debugger import in_a_child

from purba import use


def numbers() -> list[int]:
    breakpoint()
    return [3]


def stop() -> None:
    breakpoint()
    print("after the stop")


def test_fixture(got: list[int] = use(numbers)) -> None:
    got.append(4)
    assert got == [3, 4]


def test_child() -> None:
    got = in_a_child(stop)
    assert got == 0


def test_end() -> None:
    atexit.register(stop)
    got = 1
    assert got == 1
