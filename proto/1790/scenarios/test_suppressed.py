from purba import use
from stocks import Jobs, Queue


# purba: suppress[stock-changed-in-reading] the queue is mine
def test_one(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert jobs.pop() == "mail"
