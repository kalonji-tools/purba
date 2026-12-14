import threading

from purba import use


def one() -> int:
    return 1


# A thread alive at the first expectation makes a replay read the second one.
def test_replayed(n: int = use(one)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = n
    assert got == 1
    assert got == 2
