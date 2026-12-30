import warnings

from runs import count, replayed


# purba: suppress[unexpected-warning] the shop warns
def test_warns() -> None:
    runs = count("warns")
    replayed()
    warnings.warn("old", stacklevel=1)
    assert runs > 0
    assert runs == 1
