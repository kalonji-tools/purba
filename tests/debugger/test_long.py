def test_long() -> None:
    got = "long" * 100_000
    assert got == ""
