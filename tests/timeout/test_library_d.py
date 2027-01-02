import first


def test_passes() -> None:
    got = first.__name__
    assert got == "first"
