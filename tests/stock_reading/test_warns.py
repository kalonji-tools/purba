import warnings

from purba import use
from stocks import Jobs, Queue, Users


class LoudJobs(Jobs):
    def fingerprint(self, value: Queue, /) -> object:
        warnings.warn("old queue", DeprecationWarning, stacklevel=1)
        return value.items()


class LoudUsers(Users):
    def fingerprint(self, value: Queue, /) -> object:
        warnings.warn("old table", DeprecationWarning, stacklevel=1)
        return value.items()


def test_a_sample(jobs: Queue = use(LoudJobs)) -> None:
    jobs.put("mail")
    assert jobs.items() == ["mail"]


def test_a_checkpoint(users: Queue = use(LoudUsers)) -> None:
    users.put("ann")
    assert users.items() == ["ann"]


# A warning of the reading itself still names the line of the test.
def loud(jobs: Queue) -> list[str]:
    warnings.warn("old call", DeprecationWarning, stacklevel=1)
    return jobs.items()


def test_a_reading(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert loud(jobs) == ["mail"]
