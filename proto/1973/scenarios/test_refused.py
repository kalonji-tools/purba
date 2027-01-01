import time
from pathlib import Path
from purba import Samples, use


class Broken(Samples[int]):
    samples = 3


def waits(name):
    with open("../order.log", "a") as log:
        log.write(f"+{name}\n")
    time.sleep(0.3)
    with open("../order.log", "a") as log:
        log.write(f"-{name}\n")
    return name


def test_a():
    assert waits("a") == "a"


def test_dict(d=use(dict)):
    assert waits("DICT") == "DICT"


def test_type(d=use(type)):
    assert waits("TYPE") == "TYPE"


def test_broken(d=use(Broken)):
    assert waits("BROKEN") == "BROKEN"


def test_b():
    assert waits("b") == "b"
