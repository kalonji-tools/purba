import threading

from faker import Faker

FAKE = Faker()


# A thread alive at the first expectation makes a replay read the second one.
def test_faker_replay() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = FAKE.random_int(0, 1)
    assert got != -1
    assert got == 0
