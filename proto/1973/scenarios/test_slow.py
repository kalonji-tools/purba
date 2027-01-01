import time


def test_1():
    try:
        time.sleep(3)
    finally:
        print("undo 1"); time.sleep(5)
    assert 1 == 1


def test_2():
    try:
        time.sleep(3)
    finally:
        print("undo 2"); time.sleep(5)
    assert 2 == 2


def test_3():
    try:
        time.sleep(3)
    finally:
        print("undo 3"); time.sleep(5)
    assert 3 == 3


def test_4():
    try:
        time.sleep(3)
    finally:
        print("undo 4"); time.sleep(5)
    assert 4 == 4


def test_5():
    try:
        time.sleep(3)
    finally:
        print("undo 5"); time.sleep(5)
    assert 5 == 5


def test_6():
    try:
        time.sleep(3)
    finally:
        print("undo 6"); time.sleep(5)
    assert 6 == 6


