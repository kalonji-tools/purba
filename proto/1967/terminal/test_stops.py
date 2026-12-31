import pdb


def count() -> int:
    pdb.set_trace()
    return 3


def test_quiet() -> None:
    print("HIDDEN of the case before")
    got = 1
    assert got == 1


def test_breakpoint() -> None:
    print("before the stop")
    got = 1
    breakpoint()
    print("after the stop")
    assert got == 1


def test_set_trace_and_later_expectations() -> None:
    got = 1
    pdb.set_trace()
    assert got == 1
    assert got < 2
    assert got < 3


def test_set_trace_in_a_later_expectation() -> None:
    got = 1
    assert got == 1
    assert count() == 3
    assert count() == 3


def test_after() -> None:
    print("held again")
    got = 1
    assert got == 2
