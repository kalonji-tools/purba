import threading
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


# Purba compares two of its fingerprints, and the second time after `restore`.
class Rows(list[str]):
    def __ne__(self, other: object) -> bool:
        warnings.warn("old compare", DeprecationWarning, stacklevel=1)
        return list(self) != other


class LoudRows(Users):
    def fingerprint(self, value: Queue, /) -> object:
        return Rows(value.items())


def test_a_compare(users: Queue = use(LoudRows)) -> None:
    users.put("ann")
    assert users.items() == ["ann"]


LATE: list[threading.Thread] = []
GO = threading.Event()


def late() -> None:
    GO.wait(5)
    warnings.warn("old thread", DeprecationWarning, stacklevel=1)


# The thread of the test warns while its fingerprint runs.
class Waits(Jobs):
    def fingerprint(self, value: Queue, /) -> object:
        for thread in LATE:
            GO.set()
            thread.join()
        return value.items()


def test_a_thread(jobs: Queue = use(Waits)) -> None:
    LATE.append(threading.Thread(target=late))
    LATE[0].start()
    jobs.put("mail")
    assert jobs.items() == ["mail"]


# Its fingerprint reads in a thread of its own.
class Reads(Jobs):
    def fingerprint(self, value: Queue, /) -> object:
        rows: list[str] = []

        def read() -> None:
            warnings.warn("old driver", DeprecationWarning, stacklevel=1)
            rows.extend(value.items())

        thread = threading.Thread(target=read)
        thread.start()
        thread.join()
        return rows


def test_a_thread_of_its_own(jobs: Queue = use(Reads)) -> None:
    jobs.put("mail")
    assert jobs.items() == ["mail"]
