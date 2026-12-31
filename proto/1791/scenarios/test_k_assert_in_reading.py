import os
from pathlib import Path

from again import replays

FLAG = Path(os.environ["SCEN_FLAG"])


def again() -> bool:
    if FLAG.exists():
        return True
    FLAG.touch()
    return False


def value(checks: bool) -> int:
    if checks:
        assert checks
    return 1


def test_a_replay_reaches_an_assert() -> None:
    replays()
    checks = again()
    assert value(False) == 1
    assert value(checks) == 1
