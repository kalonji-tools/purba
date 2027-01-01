import threading, time
from pathlib import Path

threading.Thread(target=threading.Event().wait, daemon=True).start()
LOG = Path(__file__).parent.parent / "reload.log"

def waits(n):
    with LOG.open("a") as log:
        log.write(f"+{n}\n")
    time.sleep(0.1)
    with LOG.open("a") as log:
        log.write(f"-{n}\n")
    return n


def test_1():
    assert waits(1) == 1


def test_2():
    assert waits(2) == 2


def test_3():
    assert waits(3) == 3
