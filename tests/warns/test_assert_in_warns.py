import warnings

from purba import warns


def retire(shelf):
    shelf.append("Dune")
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    return 1


def test_assert_in_warns():
    shelf = []
    with warns(DeprecationWarning, match="old"):
        assert retire(shelf) == 1
    assert shelf == ["Dune"]
