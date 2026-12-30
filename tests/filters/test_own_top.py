import warnings

with warnings.catch_warnings():
    warnings.simplefilter("ignore")
    import hides


def test_one() -> None:
    got = hides.__name__
    assert got == "hides"
