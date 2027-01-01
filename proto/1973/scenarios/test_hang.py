import time


def hang_1():
    time.sleep(30)


def test_1():
    print("text 1")
    hang_1()
    assert 1 == 1

def hang_2():
    time.sleep(30)


def test_2():
    print("text 2")
    hang_2()
    assert 1 == 1

def hang_3():
    time.sleep(30)


def test_3():
    print("text 3")
    hang_3()
    assert 1 == 1

def hang_4():
    time.sleep(30)


def test_4():
    print("text 4")
    hang_4()
    assert 1 == 1

def test_ok():
    time.sleep(1.5)
    assert 1 == 1
