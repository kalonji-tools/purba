from own import catches

CAUGHT = catches()


def test_never_runs() -> None:
    assert CAUGHT == "caught"
