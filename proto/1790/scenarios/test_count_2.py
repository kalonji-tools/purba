# 2 expectations: purba takes 4n - 2 fingerprints around the readings, and this stock gets no other one.
from purba import use
from stocks import Jobs, Queue


def test_2(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert len(jobs.items()) - 1 == 1 - 1
    assert len(jobs.items()) - 2 == 1 - 2
