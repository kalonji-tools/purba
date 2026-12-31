import time

from own import goes_on, run_of


def sleeps(now: bool) -> int:
    if now:
        time.sleep(60)
    return 1


def catches_each(now: bool) -> int:
    if now:
        goes_on()
    return 1


def test_replay_sleeps() -> None:
    run = run_of("sleeps")
    assert 1 == 1
    assert sleeps(run == 2) == 1


def test_replay_goes_on() -> None:
    run = run_of("goes_on")
    assert 1 == 1
    assert catches_each(run == 2) == 1


# purba: timeout[1 s]
def test_replay_under_a_comment() -> None:
    run = run_of("comment")
    assert 1 == 1
    assert sleeps(run == 2) == 1


# Its second expectation reads otherwise alone, so purba runs the test a third time.
def test_extra_run_sleeps() -> None:
    run = run_of("extra")
    seen = [0]
    assert seen.pop() == 0
    assert len(seen) + sleeps(run == 3) == 1
