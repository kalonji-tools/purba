import subprocess

PROCESS = subprocess.Popen(["sleep", "60"], stdin=subprocess.PIPE)


def test_one() -> None:
    got = PROCESS.pid
    assert got > 0
    assert got > 1
    assert got > 2
