import first
import catches


def test_never_runs() -> None:
    got = first.__name__
    assert got == "first"
