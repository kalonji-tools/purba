import random


# No thread: on a Python with no os.getrandom, the load keeps /dev/urandom open,
# so the case reads its second expectation by replay.
def test_parity() -> None:
    got = random.randrange(10**6) % 2
    assert got != -1
    assert got == 0
