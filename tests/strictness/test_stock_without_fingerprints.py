from purba import Checkpoints, use


class Rows(Checkpoints[list[int], int]):
    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        del value[mark:]


def test_refused(rows: list[int] = use(Rows)) -> None:
    got = len(rows)
    assert got == 0
