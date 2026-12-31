import signal

from purba import use
from stocks import Queue, Users, runs

STATE = {"read": False}


# A SIGINT lands in the fingerprint after the first reading of the case.
class Stopped(Users):
    def fingerprint(self, value: Queue, /) -> object:
        if STATE.pop("read", False):
            signal.raise_signal(signal.SIGINT)
        return value.items()


def read(users: Queue) -> list[str]:
    STATE["read"] = True
    return users.items()


# The process that reads the second expectation alone counts one run, and the case none.
def test_stops(users: Queue = use(Stopped)) -> None:
    users.put("ann")
    assert read(users) == ["ann"]
    assert runs("second") == 1


def test_never_runs(users: Queue = use(Users)) -> None:
    users.put("ben")
    assert users.items() == ["ben"]
