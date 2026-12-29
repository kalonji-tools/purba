import warnings
from contextlib import suppress


class Loud(Exception):
    def __str__(self):
        warnings.warn("the text of Loud ran")
        return "closed"


def lend():
    raise Loud


def test_loud():
    with suppress(Loud):
        assert lend() == "Dune"
