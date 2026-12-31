# The thread that waits makes the process of each test load the module itself.
import threading

print("HIDDEN of each load")
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_fails() -> None:
    print("of the case")
    got = 1
    assert got == 2
