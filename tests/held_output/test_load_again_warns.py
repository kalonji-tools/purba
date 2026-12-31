# The thread that waits makes the process of each test load the module itself.
import threading

exec(compile("1 is 1", "made.py", "exec"))
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_passes() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1
