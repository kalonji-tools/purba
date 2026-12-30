import os
import subprocess
import sys
import time
import warnings
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use
from stocks import Jobs, Queue


class Live(Samples[list], Fingerprints[list]):
    """Its fingerprint gives the live list."""

    def sample(self):
        return []

    def discard(self, value, /):
        pass

    def fingerprint(self, value, /):
        return value


def test_a_live_fingerprint(items: list = use(Live)) -> None:
    items.append(1)

    assert items.pop() == 1


class Copied(Live):
    def fingerprint(self, value, /):
        return list(value)


def test_a_copied_fingerprint(items: list = use(Copied)) -> None:
    items.append(1)

    assert items.pop() == 1


def test_a_copied_fingerprint_second(items: list = use(Copied)) -> None:
    items.append(1)

    assert len(items) == 1
    assert items.pop() == 1


class Clock(Live):
    """Its fingerprint never repeats."""

    def fingerprint(self, value, /):
        return time.monotonic_ns()


def test_a_fingerprint_that_never_repeats(items: list = use(Clock)) -> None:
    items.append(1)

    assert items == [1]


class Asserts(Live):
    """Its fingerprint asserts, and takes one branch only."""

    def fingerprint(self, value, /):
        assert isinstance(value, list), "a list"
        if value:
            return list(value)
        return "empty"


def test_a_fingerprint_that_asserts(items: list = use(Asserts)) -> None:
    items.append(1)

    assert items == [1]
    assert len(items) == 1


def test_a_fingerprint_that_asserts_then_a_raise(items: list = use(Asserts)) -> None:
    items.append(1)

    assert items == [1]
    assert items[4] == 1


class Warns(Live):
    def fingerprint(self, value, /):
        warnings.warn("old", DeprecationWarning, stacklevel=1)
        return list(value)


def test_a_fingerprint_that_warns(items: list = use(Warns)) -> None:
    items.append(1)

    assert items == [1]


# A process that the act started goes on writing.
def test_a_writer_beside_the_reading(jobs: Queue = use(Jobs)) -> None:
    code = (
        "import sys,time,json\n"
        "for n in range(400):\n"
        "    open(sys.argv[1], 'w').write(json.dumps([n]))\n"
        "    time.sleep(0.001)\n"
    )
    writer = subprocess.Popen([sys.executable, "-c", code, str(jobs.path)])
    time.sleep(0.2)

    assert (time.sleep(0.05), jobs.path.suffix)[1] == ".json"
    assert writer.poll() == None


# The test forks, and its child reads the expectations too.
def test_a_fork(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    child = os.fork()
    if child:
        os.waitpid(child, 0)

    assert jobs.items() == ["mail"]
    assert len(jobs.items()) == 1
