from store.shop import loud, retired


def test_library() -> None:
    got = loud()
    assert got == 1


def test_caller() -> None:
    got = retired()
    assert got == 1
