import pathlib
import time


def test_quiet_0() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_quiet_1() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_quiet_2() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_writer() -> None:
    time.sleep(0.05)
    with pathlib.Path("written.txt").open("a") as file:
        file.write("row\n")
    got = 1
    assert got == 1


def test_quiet_3() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_quiet_4() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_quiet_5() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_quiet_6() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


