from runs import count, replayed


def test_passes() -> None:
    runs = count("passes")
    replayed()
    assert runs > 0
    assert runs == 1


# The replay reads 2, and no other run does.
def test_fails() -> None:
    runs = count("fails")
    replayed()
    assert runs > 0
    assert runs == 2
