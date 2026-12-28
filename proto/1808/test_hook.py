import own


def test_reads_the_hook() -> None:
    got = own.three()
    assert got == 3
    assert own.held() == "back"


def test_own_hook() -> None:
    own.hook()
    got = own.three()
    assert got == 3
    assert breakpoint() == "hooked"
