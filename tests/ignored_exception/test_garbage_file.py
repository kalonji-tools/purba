held = [open("/dev/null", "rb", 0)]
held.append(held)
del held


def test_passes() -> None:
    got = 1
    assert got == 1
