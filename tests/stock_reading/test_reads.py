from collections.abc import Iterator
from contextlib import contextmanager

from purba import use
from stocks import Jobs, Queue


@contextmanager
def session(jobs: Queue) -> Iterator[Queue]:
    yield jobs
    jobs.put("closed")


# On its way to the second expectation, the process that reads it alone leaves the `with`.
def test_a_with_writes_as_it_ends(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    with session(jobs) as opened:
        assert opened.path.name == "jobs.txt"
    assert jobs.items()[0] == "mail"
