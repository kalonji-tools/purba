import os

saved = os.dup(1)
log = os.open("../app.log", os.O_WRONLY | os.O_CREAT | os.O_APPEND)
os.dup2(log, 1)
breakpoint()
os.dup2(saved, 1)
os.close(saved)
os.close(log)


def test_fails() -> None:
    print("of the test")
    got = 1
    assert got == 2
