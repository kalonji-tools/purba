import time


def test_0() -> None:
    for line in range(3):
        print(f"test_0 line {line}", flush=True)
        time.sleep(0.02)
    got = 1
    assert got == 1


def test_1() -> None:
    for line in range(3):
        print(f"test_1 line {line}", flush=True)
        time.sleep(0.02)
    got = 1
    assert got == 1


def test_2() -> None:
    for line in range(3):
        print(f"test_2 line {line}", flush=True)
        time.sleep(0.02)
    got = 1
    assert got == 1


def test_3() -> None:
    for line in range(3):
        print(f"test_3 line {line}", flush=True)
        time.sleep(0.02)
    got = 1
    assert got == 1


