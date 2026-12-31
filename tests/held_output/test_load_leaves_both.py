# The thread that waits makes the process of each test load the module itself.
import os
import threading

print("HIDDEN of the load")
log = os.open("../app.log", os.O_WRONLY | os.O_CREAT | os.O_APPEND)
os.dup2(log, 1)
os.dup2(log, 2)
os.close(log)
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_fails() -> None:
    got = 1
    assert got == 2
