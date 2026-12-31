import atexit

print("before the load fails")
atexit.register(print, "as the module's process ends")
raise RuntimeError("no database")


def test_never() -> None:
    got = 1
    assert got == 1
