import signal

from purba import use
from stocks import BESIDE, Queue, Users


# Its second fingerprint is the one before the reading, and a SIGINT lands in it.
class Stopped(Users):
    taken = 0

    def fingerprint(self, value: Queue, /) -> object:
        self.taken += 1
        if self.taken == 2:
            signal.raise_signal(signal.SIGINT)
        return value.items()


def read(users: Queue) -> list[str]:
    (BESIDE / "read").touch()
    return users.items()


def test_stops(users: Queue = use(Stopped)) -> None:
    users.put("ann")
    assert read(users) == ["ann"]


def test_never_runs(users: Queue = use(Users)) -> None:
    users.put("ben")
    assert users.items() == ["ben"]
