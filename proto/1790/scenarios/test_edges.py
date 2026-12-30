from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use
from stocks import Jobs, Queue


class Kept(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self):
        path = Path("../kept.txt").resolve()
        if not path.exists():
            path.write_text("")
        return path

    def checkpoint(self, value, /):
        return 0

    def restore(self, value, mark, /):
        pass  # forgets the change

    def fingerprint(self, value, /):
        return value.read_text()


class Odd:
    def __ne__(self, other):
        raise ValueError("ambiguous")


class Ambiguous(Samples[list], Fingerprints[list]):
    def sample(self):
        return [1]

    def discard(self, value, /):
        pass

    def fingerprint(self, value, /):
        return Odd()


def write(path):
    path.write_text("x")
    return 1


def both(one, two):
    one.pop()
    two.pop()
    return 1


def helper(jobs):
    assert jobs.items()
    return jobs


def test_an_earlier_fault(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    helper(jobs)

    assert jobs.pop() == "mail"


def test_two_stocks(one: Queue = use(Jobs), two: list = use(Ambiguous)) -> None:
    one.put("mail")

    assert both(one, two) == 1


def test_compare_raises(two: list = use(Ambiguous)) -> None:
    two.append(2)

    assert len(two) == 2


def test_restore_forgets(kept: Path = use(Kept)) -> None:
    kept.write_text("")

    assert write(kept) == 1


def test_later(kept: Path = use(Kept)) -> None:
    text = kept.read_text()

    assert text == ""
