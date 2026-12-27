import warnings

with warnings.catch_warnings():
    warnings.simplefilter("ignore")
    import loud


def test_own() -> None:
    assert loud.__name__ == "loud"
