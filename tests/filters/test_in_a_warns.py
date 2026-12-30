from library import edit, quiet, warn_now
from purba import warns


def test_library() -> None:
    with warns(UserWarning, match="now"):
        with quiet():
            warn_now()


def test_edit() -> None:
    with warns(UserWarning, match="now"):
        warn_now() + edit()
