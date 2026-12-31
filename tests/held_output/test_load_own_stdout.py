# The thread that waits makes the process of each test load the module itself.
import os
import threading

log = os.open("../app.log", os.O_WRONLY | os.O_APPEND)
os.dup2(log, 1)
os.close(log)
print("of a load")
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_passes() -> None:
    got = 1
    assert got == 1
