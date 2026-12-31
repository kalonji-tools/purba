import os
import signal

from purba import Checkpoints, Fingerprints, use
from stocks import Jobs, Queue


def checked(jobs: Queue) -> Queue:
    assert jobs.items() == ["mail"]
    return jobs


def test_an_earlier_breach(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    same = checked(jobs)
    assert same.pop() == "mail"


# purba: known_failure[the queue drops a bill]
def test_a_known_failure(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert jobs.pop() == "bill"


def die(case: int) -> int:
    if os.getpid() == case:
        os.kill(case, signal.SIGKILL)
    return 1


def test_dies_after_the_change(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    case = os.getpid()
    assert jobs.pop() == "mail"
    assert die(case) == 1


# Its restore puts nothing back.
class Kept(Checkpoints[Queue, int], Fingerprints[Queue]):
    def open(self) -> Queue:
        return Queue("kept.txt")

    def checkpoint(self, value: Queue, /) -> int:
        return 0

    def restore(self, value: Queue, mark: int, /) -> None:
        pass

    def fingerprint(self, value: Queue, /) -> object:
        return value.items()


def test_stays_changed(kept: Queue = use(Kept)) -> None:
    kept.put("one")
    kept.put("two")
    assert kept.pop() == "one"


def test_later(kept: Queue = use(Kept)) -> None:
    items = kept.items()
    assert items == []
