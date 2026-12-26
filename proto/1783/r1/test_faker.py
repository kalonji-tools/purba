from faker import Faker

FAKE = Faker()


def test_name() -> None:
    got = FAKE.first_name()
    assert got != ""
