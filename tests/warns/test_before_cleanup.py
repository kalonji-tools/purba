import sys
import warnings

from purba import warns


def retire(shelf):
    shelf.append("Dune")
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    warnings.filterwarnings("ignore", category=ResourceWarning)
    return 1


def lend(shelf):
    shelf.append("Dune")
    sys.unraisablehook = print
    return 1


# purba: suppress[assert-before-expectation] the act checks what retire gives
def test_filter_in_warns():
    shelf = []
    with warns(DeprecationWarning, match="old"):
        assert retire(shelf) == 1
    assert shelf == ["Dune"]


# purba: suppress[assert-before-expectation] the act checks what lend gives
def test_hook_in_failed_warns():
    shelf = []
    with warns(DeprecationWarning, match="old"):
        assert lend(shelf) == 1
    assert shelf == ["Dune"]
