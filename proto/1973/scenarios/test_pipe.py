import time
from pathlib import Path


def test_quick():
    time.sleep(0.2)
    assert 1 == 1


def test_second():
    time.sleep(0.5)
    assert 1 == 1


def test_slow():
    Path("slow-started").write_text("x")
    try:
        time.sleep(5)
    finally:
        Path("slow-undone").write_text("x")
    assert 2 == 2


def test_beside():
    time.sleep(0.8)
    Path("beside-ended").write_text("x")
    assert 3 == 3


def test_never():
    time.sleep(0.1)
    Path("never").write_text("x")
    assert 3 == 3
