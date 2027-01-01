import sys


def test_1():
    sys.stdout.write("1" * 3_000_000 + "\n")
    got = 1
    assert got == 0


def test_2():
    sys.stdout.write("2" * 3_000_000 + "\n")
    got = 2
    assert got == 0


def test_3():
    sys.stdout.write("3" * 3_000_000 + "\n")
    got = 3
    assert got == 0


def test_4():
    sys.stdout.write("4" * 3_000_000 + "\n")
    got = 4
    assert got == 0


def test_5():
    sys.stdout.write("5" * 3_000_000 + "\n")
    got = 5
    assert got == 0


def test_6():
    sys.stdout.write("6" * 3_000_000 + "\n")
    got = 6
    assert got == 0
