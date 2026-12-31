import subprocess

from purba import use


def daemon() -> int:
    subprocess.run(["sh", "-c", "sleep 20 >/dev/null 2>&1 & echo $! >>../pids"], check=True)
    return 8001


def test_takes(port: int = use(daemon)) -> None:
    got = port + 1
    assert got == 8002
