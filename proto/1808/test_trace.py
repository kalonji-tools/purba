import pdb


def test_traced() -> None:
    got = 1
    print("traced writes")
    pdb.set_trace()
    print("between")
    pdb.set_trace()
    assert got == 1
