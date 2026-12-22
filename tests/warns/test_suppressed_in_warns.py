import warnings

from purba import warns


def retire(shelf):
    shelf.append("Dune")
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    return 1


# purba: suppress[assert-before-expectation] the act checks what retire gives
def test_misses():
    shelf = []
    with warns(DeprecationWarning, match="old"):
        assert retire(shelf) == 2
    assert shelf == ["Dune"]
