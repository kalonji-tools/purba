import os
import signal

from own import log, started, until

ZYGOTE = os.getpid()


def test_kills() -> None:
    log("+kills")
    until(lambda: "runs on" in started())
    os.kill(ZYGOTE, signal.SIGKILL)
    assert 1 == 1


# Once its zygote ended, no process can fork a replay for it, and it needs none.
def test_runs_on() -> None:
    log("+runs on")
    until(lambda: os.getppid() != ZYGOTE)
    got = 1
    assert got == 2


def test_never_starts() -> None:
    log("+never")
    assert 1 == 1
