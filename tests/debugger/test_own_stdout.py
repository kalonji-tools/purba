import os


def test_stops() -> None:
    log = os.open("../app.log", os.O_RDWR | os.O_APPEND)
    os.dup2(log, 1)
    os.close(log)
    print("to the log")
    got = 1
    breakpoint()
    assert got == 1
