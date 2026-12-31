"""A test that may run longer than the run says, one that may not, and a comment of each form."""

from own import pause


# purba: timeout[60 s]
def test_may_run_longer() -> None:
    pause(1.5)
    got = 1
    assert got == 1


def test_takes_the_limit_of_the_run() -> None:
    pause(1.5)
    got = 1
    assert got == 1


# purba: timeout[60s]
def test_writes_no_space() -> None:
    pause(1.5)
    got = 1
    assert got == 1
