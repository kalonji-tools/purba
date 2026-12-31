import sys


def test_leaves_a_colour_on() -> None:
    print("\x1b[31mred, with no newline", end="")
    raise ValueError("no")


def test_writes_carriage_returns() -> None:
    print("row 1\rrow 2\rrow 3")
    print()
    print("test_bytes.py::test_other passed")
    raise ValueError("no")


def test_writes_no_utf_8() -> None:
    sys.stdout.buffer.write(b"\xff\n")
    raise ValueError("no")
