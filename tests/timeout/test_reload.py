import threading
import time

# A thread that the load leaves alive makes the process of each test load the module again.
threading.Thread(target=threading.Event().wait, daemon=True).start()
time.sleep(1.4)


# purba: timeout[1 s]
def test_with_a_comment() -> None:
    assert 1 == 1


def test_waits_after_the_load() -> None:
    time.sleep(1.4)
    assert 1 == 1
