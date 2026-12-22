import sys
import warnings

from purba import warns


def retire(shelf):
    shelf.append("Dune")
    sys.unraisablehook = print
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    return 1


# purba: suppress[assert-before-expectation] the act checks what retire gives
def test_hook_in_warns():
    shelf = []
    with warns(DeprecationWarning, match="old"):
        assert retire(shelf) == 1
    assert shelf == ["Dune"]
