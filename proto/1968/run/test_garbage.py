import pdb


class Noisy:
    def __del__(self) -> None:
        print("let go")


def act() -> int:
    noisy = Noisy()
    pdb.set_trace()
    return len(str(noisy)[:3])


def test_garbage() -> None:
    got = act()
    print("after the act")
    assert got == 3
