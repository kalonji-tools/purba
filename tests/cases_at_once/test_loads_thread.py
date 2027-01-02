import threading

from own import runs

threading.Thread(target=threading.Event().wait, daemon=True).start()


# A replay reads its second expectation, and the next test waits for that one too.
def test_one() -> None:
    got = runs("one")
    assert got == "two"
    assert got == "three"


def test_two() -> None:
    assert runs("two") == "two"
