import pdb

at_the_top = pdb.Pdb()


class Sub(pdb.Pdb):
    def set_trace(self, *args, **kwargs) -> None:
        super().set_trace(*args, **kwargs)


def test_reuses_its_own() -> None:
    mine = pdb.Pdb()
    mine.set_trace()
    print("between")
    mine.set_trace()
    assert 1 == 1


def test_reuses_the_one_of_the_load() -> None:
    print("before")
    at_the_top.set_trace()
    assert 1 == 1


def test_holds_none() -> None:
    pdb.Pdb().set_trace()
    Sub().set_trace()
    assert 1 == 1
