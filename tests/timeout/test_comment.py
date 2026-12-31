import time

from purba import case


# purba: timeout[60 s]
def test_may_run_longer() -> None:
    time.sleep(2.5)
    assert 1 == 1


# purba: timeout[60s]
def test_writes_no_space() -> None:
    time.sleep(2.5)
    assert 1 == 1


# purba: timeout[1 s]
def test_may_run_less(seconds: int) -> None:
    time.sleep(seconds)
    assert 1 == 1


none = case(test_may_run_less, seconds=0)
minute = case(test_may_run_less, seconds=60)
hour = case(test_may_run_less, seconds=3600)


def test_has_the_limit_of_the_run() -> None:
    time.sleep(60)
    assert 1 == 1
