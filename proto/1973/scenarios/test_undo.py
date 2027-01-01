import time
from pathlib import Path


def test_1():
    Path("started-1").touch()
    try:
        time.sleep(20)
    finally:
        Path("undone-1").touch()
    assert 1 == 1


def test_2():
    Path("started-2").touch()
    try:
        time.sleep(20)
    finally:
        Path("undone-2").touch()
    assert 2 == 2


def test_3():
    Path("started-3").touch()
    try:
        time.sleep(20)
    finally:
        Path("undone-3").touch()
    assert 3 == 3


def test_4():
    Path("started-4").touch()
    try:
        time.sleep(20)
    finally:
        Path("undone-4").touch()
    assert 4 == 4


def test_5():
    Path("started-5").touch()
    try:
        time.sleep(20)
    finally:
        Path("undone-5").touch()
    assert 5 == 5
