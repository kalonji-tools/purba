import threading

from purba import case


# A thread alive at the first expectation makes a replay read the second one.
def test_replayed(n: int, first: int, second: int) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = n
    assert got == first
    assert got == second


# A replay reads the inputs of its own case, and not of the first case.
fine = case(test_replayed, n=2, first=2, second=2)
again = case(test_replayed, n=1, first=1, second=2)
