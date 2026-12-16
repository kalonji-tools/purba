class Door:
    def __init__(self) -> None:
        self.count = 0

    def __enter__(self) -> int:
        try:
            return self.counts
        except AttributeError as error:
            error.add_note("a door keeps a count")
            raise

    def __exit__(self, *raised: object) -> bool:
        return False


def test_door() -> None:
    with Door():
        total = 1
    assert total == 1


class Gate:
    def __init__(self) -> None:
        self.count = 0

    def __enter__(self) -> int:
        return 0

    def __exit__(self, *raised: object) -> bool:
        try:
            return self.counts
        except AttributeError as error:
            error.add_note("a gate keeps a count")
            raise


def test_gate() -> None:
    with Gate():
        total = 1
    assert total == 1
