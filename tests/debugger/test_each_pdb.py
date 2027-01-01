import pdb
import sys

of_the_load = pdb.Pdb()


def test_pdb_of_the_load() -> None:
    print("before the stop")
    of_the_load.set_trace()
    got = 1
    assert got == 1


def test_own_pdb() -> None:
    own = pdb.Pdb()
    own.set_trace()
    print("between the stops")
    own.set_trace()
    got = 1
    assert got == 1


def test_post_mortem() -> None:
    for word in ("one", "two"):
        try:
            int(word)
        except ValueError as error:
            print("caught", word)
            pdb.post_mortem(error.__traceback__)
    got = 1
    assert got == 1


class Own(pdb.Pdb):
    def set_trace(self, *_: object) -> None:
        super().set_trace(sys._getframe(1))


def test_subclass() -> None:
    own = Own()
    own.set_trace()
    print("between the stops")
    own.set_trace()
    got = 1
    assert got == 1
