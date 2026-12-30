from processes import leave

leave("sleep", "20")
raise ConnectionError("refused")


def test_one() -> None:
    got = 1 + 1
    assert got == 2
