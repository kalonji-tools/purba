import threading

from again import count, start

# The process makes each case load the module, and the thread gives it a replay.
LEFT = start()
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_leaves() -> None:
    run = count("leaves")
    assert run > 0
    assert run > -1
    assert run > -2


# purba: suppress[process-left-alive] the daemon ends by itself
def test_says_why() -> None:
    run = count("why")
    assert run > 0
    assert run > -1
    assert run > -2
