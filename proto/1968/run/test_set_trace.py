import pdb


def test_set_trace() -> None:
    for n in range(3):
        print("turn", n)
        pdb.set_trace(header="the header")
    assert 1 == 1
