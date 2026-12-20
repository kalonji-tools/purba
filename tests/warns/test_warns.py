import warnings

from purba import raises, warns


def retire():
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    return 1


def shout():
    warnings.warn("loud", UserWarning)
    return 1


def close():
    warnings.warn("closing", UserWarning)
    raise KeyError("shut")


def test_deprecation():
    with warns(DeprecationWarning, match="^old$") as caught:
        retire()
    assert str(caught.value) == "old"


def test_alone():
    with warns(UserWarning, match="loud"):
        shout()


def test_none():
    with warns(DeprecationWarning, match="^old$"):
        int("1")


def test_other_message():
    with warns(UserWarning, match="^quiet$"):
        shout()


def test_warns_then_raises():
    with warns(UserWarning, match="closing"):
        with raises(KeyError, match="shut"):
            close()


def test_reverse():
    with raises(KeyError, match="shut"):
        with warns(UserWarning, match="closing"):
            close()


def test_reverse_in_a_loop():
    with raises(KeyError, match="shut"):
        for _ in range(1):
            with warns(UserWarning, match="closing"):
                close()
