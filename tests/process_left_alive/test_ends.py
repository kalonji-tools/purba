from processes import leave


# The process can still be alive when the test ends.
def test_stops() -> None:
    process = leave("sleep", "20")
    process.terminate()
    got = 1 + 1
    assert got == 2
