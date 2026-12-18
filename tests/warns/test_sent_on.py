import warnings

from purba import warns


def say():
    warnings.warn("loud", UserWarning)


def lend():
    warnings.warn("old", DeprecationWarning)
    say()
    say()


def test_sent_on():
    with warns(DeprecationWarning, match="^old$"):
        lend()
