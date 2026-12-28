import pdb


class Sum:
    def add(self, one: int) -> int:
        pdb.Pdb().set_trace()
        return one + 1


def test_own_pdb() -> None:
    got = Sum().add(41)
    assert got == 42
