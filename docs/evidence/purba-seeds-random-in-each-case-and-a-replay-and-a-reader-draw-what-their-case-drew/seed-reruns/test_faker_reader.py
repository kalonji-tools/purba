from faker import Faker

FAKE = Faker()


# A reader reads the second expectation alone, and its reading draws from Faker's shared generator.
def test_faker_reader() -> None:
    got = [0, 1]
    assert got != []
    assert FAKE.random_int(0, 1) == 0
