from processes import leave

leave("sleep", "20")
leave("sleep", "20")


def test_starts() -> None:
    process = leave("sleep", "19")
    got = process.poll()
    assert got is None
