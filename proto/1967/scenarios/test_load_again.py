"""The load leaves a thread alive, so each test loads the module again."""

import threading

print("HIDDEN of each load")
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_one() -> None:
    print("of the first case")
    got = 1
    assert got == 2


def test_two() -> None:
    print("HIDDEN of the second case")
    got = 1
    assert got == 1
