from pathlib import Path

from runs import count, replayed

SEEN = []


def log(words: str) -> None:
    with Path("../log.txt").open("a") as file:
        file.write(words)


def first() -> int:
    log(" first")
    SEEN.append(1)
    return len(SEEN)


def second() -> int:
    log(" second")
    return len(SEEN)


def third() -> int:
    log(" third")
    return 3


def test_forked() -> None:
    log("\nrun")
    assert first() == 1
    assert second() == 1
    assert third() == 3


def test_replayed() -> None:
    log("\nrun")
    replayed()
    assert first() == 1
    assert second() == 1
    assert third() == 3


# The count of the last expectation differs too, and purba looks for the cause of
# the first difference alone.
def test_cause() -> None:
    runs = count("cause")
    seen = [1]
    replayed()
    assert seen.pop() == 1
    assert len(seen) == 0
    assert runs == 1
