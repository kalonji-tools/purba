# CPython's own code raises as the generator goes, since it yields again.
from collections.abc import Iterator


def rows() -> Iterator[str]:
    while True:
        try:
            yield "Emma"
        except GeneratorExit:
            continue


def first() -> str:
    return next(rows())


def test_first() -> None:
    got = first()
    assert got == "Emma"
