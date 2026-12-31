import pdb


def test_mixed() -> None:
    for n in range(2):
        breakpoint()
        pdb.set_trace()
    assert 1 == 1
