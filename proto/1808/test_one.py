import time


def test_slow() -> None:
    print("slow writes")
    time.sleep(1)
    got = 1
    assert got == 1


def test_debugged() -> None:
    total = 41
    print("debugged writes before the prompt")
    breakpoint()
    print("debugged writes after the prompt")
    assert total == 41


def test_fails() -> None:
    print("fails writes")
    total = 41
    assert total == 42


def test_passes() -> None:
    print("passes writes")
    got = 1
    assert got == 1
