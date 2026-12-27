import edits
from app import warn_now


def test_library_edits() -> None:
    got = warn_now()
    assert got == 1
