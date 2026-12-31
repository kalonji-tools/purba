from pathlib import Path

from processes import leave

leave("sleep", "20")
if len(Path("../pids").read_text().splitlines()) == 2:
    raise ConnectionError("refused")


def test_one() -> None:
    got = 1 + 1
    assert got == 2
