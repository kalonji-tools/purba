from cases import raises, warns
from library import Closed, close_with_warning

# R4: a `warns` may hold a `raises`; a `raises` that holds a `warns` is refused


def test_warns_holds_raises():
    with warns(UserWarning, match="soon"):
        with raises(Closed, match="closed"):
            close_with_warning()


def test_raises_holds_warns():
    with raises(Closed, match="closed"):
        with warns(UserWarning, match="soon"):
            close_with_warning()
