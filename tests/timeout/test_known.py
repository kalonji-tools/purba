import time


# purba: known_failure[the server never answers]
def test_known_failure() -> None:
    time.sleep(60)
    assert 1 == 1
