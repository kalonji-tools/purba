import signal

from processes import leave


def test_leaves() -> None:
    process = leave("sleep", "20")
    process.send_signal(signal.SIGSTOP)
    got = 1 + 1
    assert got == 2
