from purba import case, use
from shelves import shelf


def boom() -> int:
    raise ConnectionError("a fixture ran")


def stocked(books: tuple[str, ...] = ("Dune",)) -> list[str]:
    return list(books)


def cat(library: list[str] = use(stocked)) -> str:
    return library[0]


def pair(a: int = 1, b: int = 2) -> int:
    return a + b


def test_default(n: int = use(boom), library: list[str] = use(stocked, ("Emma",))) -> None:
    got = library
    assert got == ["Emma"]


def test_two(n: int = use(pair, 3, 4)) -> None:
    got = n
    assert got == 7


def test_more(n: int = use(pair, 3, 4, 5)) -> None:
    got = n
    assert got == 7


def test_other(n: int = use(boom), library: list[str] = use(shelf)) -> None:
    got = library
    assert got == ["Emma"]


def test_member(n: int, member: str, seen: str) -> None:
    got = member
    assert got == seen


emma = case(test_member, n=use(boom), member=use(cat, library=use(stocked, ("Emma",))), seen="Emma")
