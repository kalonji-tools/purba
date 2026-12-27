import warnings

with warnings.catch_warnings(action="ignore"):
    import loud


def test_own() -> None:
    assert loud.__name__ == "loud"
