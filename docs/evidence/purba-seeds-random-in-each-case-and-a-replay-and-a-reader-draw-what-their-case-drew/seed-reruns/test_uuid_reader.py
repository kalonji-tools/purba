import uuid


# A reader reads the second expectation alone, and its reading draws from uuid4.
def test_uuid_reader() -> None:
    got = [0, 1]
    assert got != []
    assert uuid.uuid4().int % 2 == 0
