from processes import leave


def test_starts() -> None:
    leave("./aaaaaaaaaaaaaaé")
    got = 1 + 1
    assert got == 2
