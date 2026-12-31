from purba import use
from stocks import Jobs, Queue


def test_the_value(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert int(jobs.pop()) == 1


# Its comparison takes the item, and then raises.
class Odd:
    def __init__(self, jobs: Queue) -> None:
        self.jobs = jobs

    def __eq__(self, other: object) -> bool:
        raise ValueError(f"no {self.jobs.pop()} to compare")

    __hash__ = None  # type: ignore[assignment]


def test_the_comparison(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    got = Odd(jobs)
    assert got == 1


def test_an_item_of_an_all(jobs: Queue = use(Jobs)) -> None:
    jobs.put("1")
    jobs.put("mail")
    assert all(int(jobs.pop()) == 1 for _ in range(2))
