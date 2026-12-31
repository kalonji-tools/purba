from purba import use
from stocks import Jobs, Queue, hold, runs


def test_no_replay(jobs: Queue = use(Jobs)) -> None:
    hold()
    runs("replays")
    jobs.put("mail")
    assert jobs.pop() == "mail"
    assert jobs.path.name == "jobs.txt"
