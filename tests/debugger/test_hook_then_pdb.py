import pdb


def test_hook_then_pdb() -> None:
    breakpoint()
    print("between the stops")
    pdb.set_trace()
    got = 1
    assert got == 1
