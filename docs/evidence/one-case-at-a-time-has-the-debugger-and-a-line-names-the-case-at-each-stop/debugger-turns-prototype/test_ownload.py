import threading
import time

threading.Thread(target=time.sleep, args=(60,), daemon=True).start()  # each test then loads the module in its own process
total = 4 + 3
breakpoint()


def test_total():
    assert total == 7


def test_total_again():
    assert total == 7
