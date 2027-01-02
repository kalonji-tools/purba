# purba: suppress-module[process-left-alive] the server serves each test
import subprocess

from own import runs

CHILD = subprocess.Popen(["sleep", "60"])


def test_one() -> None:
    assert runs("one") == "one"


def test_two() -> None:
    assert runs("two") == "two"
