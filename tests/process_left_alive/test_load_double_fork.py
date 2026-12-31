import subprocess

subprocess.run(["sh", "-c", "sleep 20 >/dev/null 2>&1 & echo $! >>../pids"], check=True)


def test_one() -> None:
    got = 1 + 1
    assert got == 2
