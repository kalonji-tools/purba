import signal

from purba import use
from stocks import Queue, Users, runs

STATE = {"read": False}


# A SIGINT lands as purba shows the two around the first reading of the case.
class Print(list[str]):
    def __repr__(self) -> str:
        if STATE.pop("read", False):
            signal.raise_signal(signal.SIGINT)
        return super().__repr__()


class Stopped(Users):
    def fingerprint(self, value: Queue, /) -> object:
        return Print(value.items())


def put(users: Queue) -> int:
    STATE["read"] = True
    users.put("bob")
    return len(users.items())


# The process that reads the second expectation alone counts one run, and the case none.
def test_stops(users: Queue = use(Stopped)) -> None:
    users.put("ann")
    assert put(users) == 2
    assert runs("second") == 1


def test_never_runs(users: Queue = use(Users)) -> None:
    users.put("ben")
    assert users.items() == ["ben"]
