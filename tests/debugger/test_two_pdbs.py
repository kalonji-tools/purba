import pdb


def test_two_pdbs() -> None:
    one, two, _never_stops = pdb.Pdb(), pdb.Pdb(), pdb.Pdb()
    print("before the first stop")
    one.set_trace()
    print("between the stops")
    two.set_trace()
    got = 1
    assert got == 1
