from runs import count, replayed

SEEN = []


# The third run is the first extra run, which reads in order.
def first(runs: int) -> int:
    SEEN.append(1)
    if runs == 3:
        assert SEEN == [1]
    return 1


def second(runs: int) -> int:
    if runs == 3:
        assert SEEN == [1]
    return len(SEEN)


def test_its_own() -> None:
    runs = count("its_own")
    replayed()
    assert SEEN.append(1) is None
    assert second(runs) == 1


def test_one_before() -> None:
    runs = count("one_before")
    replayed()
    assert first(runs) == 1
    assert len(SEEN) == 1
