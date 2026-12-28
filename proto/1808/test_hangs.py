import time


def hang(name: str) -> None:
    print(f"{name} waits for a lock")
    while True:
        try:
            time.sleep(60)
        except KeyboardInterrupt:
            print(f"{name} holds the first interrupt back")


def test_a() -> None:
    hang("a")
    got = 1
    assert got == 1


def test_b() -> None:
    print("b writes")
    got = 1
    assert got == 2


def test_c() -> None:
    got = 1
    assert got == 1


def test_d() -> None:
    hang("d")
    got = 1
    assert got == 1


def test_e() -> None:
    try:
        time.sleep(60)
    except KeyboardInterrupt:
        time.sleep(60)
    got = 1
    assert got == 1


def test_f() -> None:
    hang("f")
    got = 1
    assert got == 1


def test_never_starts() -> None:
    got = 1
    assert got == 1
