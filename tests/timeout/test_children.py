import subprocess


def test_run() -> None:
    assert subprocess.run(["sleep", "61"], check=False).returncode == 0


def test_popen() -> None:
    assert subprocess.Popen(["sleep", "62"]).wait() == 0
