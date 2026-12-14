from purba import use

CALLS: list[int] = []


class Database:
    def __init__(self, name: str) -> None:
        self.name = name


def source() -> Database:
    return Database("source")


def target() -> Database:
    return Database("target")


def library(books: tuple[str, ...] = ("Dune", "Emma")) -> list[str]:
    return list(books)


def shelf(books: list[str] = use(library)) -> list[str]:
    return books


def shelf_by_place(books: list[str] = use(library), /) -> list[str]:
    return books


def counted() -> int:
    CALLS.append(1)
    return 1


def via(n: int = use(counted)) -> int:
    return n


def loose(*args: int, **kwargs: int) -> int:
    return 1 + len(args) + len(kwargs)


def test_copy(src: Database = use(source), dst: Database = use(target)) -> None:
    names = [src.name, dst.name]
    assert names == ["source", "target"]


def test_shared(mine: list[str] = use(shelf), books: list[str] = use(library)) -> None:
    books.append("Ulysses")
    assert mine == ["Dune", "Emma", "Ulysses"]


def test_twice(first: list[str] = use(library), second: list[str] = use(library)) -> None:
    first.append("Ulysses")
    assert second == ["Dune", "Emma", "Ulysses"]


def test_once(a: int = use(counted), b: int = use(counted), c: int = use(via)) -> None:
    calls = len(CALLS)
    assert calls == 1


def test_by_place(books: list[str] = use(library), /) -> None:
    count = len(books)
    assert count == 2


def test_places(
    k: int = 5, a: Database = use(source), b: Database = use(target), /
) -> None:
    got = [k, a.name, b.name]
    assert got == [5, "source", "target"]


def test_fixture_by_place(books: list[str] = use(shelf_by_place)) -> None:
    count = len(books)
    assert count == 2


def test_by_key(*, books: list[str] = use(library)) -> None:
    count = len(books)
    assert count == 2


def test_loose(n: int = use(loose), *args: int, **kwargs: int) -> None:
    got = n
    assert got == 1
