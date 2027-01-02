import first
import goes_on


def test_never_runs() -> None:
    got = first.__name__
    assert got == "first"
