import warnings


def test_deprecated() -> None:
    with warnings.catch_warnings(record=True) as caught:
        warnings.warn("old", DeprecationWarning, stacklevel=1)
    assert len(caught) == 1
