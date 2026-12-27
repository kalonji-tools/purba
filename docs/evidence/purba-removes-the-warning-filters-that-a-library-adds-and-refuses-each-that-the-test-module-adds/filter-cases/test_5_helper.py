import quiet_all
from app import warn_now


def test_after_the_helper() -> None:
    got = warn_now()
    assert got == 1
