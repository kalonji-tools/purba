# A statement above the imports, so that purba itself forks the zygote.
TOP = None
from daemons import stop_at_once


# Linux keeps one SIGCHLD for all the children that end while purba stands still:
# https://man7.org/linux/man-pages/man7/signal.7.html
def test_stops() -> None:
    left = stop_at_once(4)
    assert left == []
