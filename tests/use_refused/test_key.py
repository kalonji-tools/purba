from purba import case, use


def boom() -> int:
    raise ConnectionError("a fixture ran")


def stocked(books: tuple[str, ...] = ("Dune",)) -> list[str]:
    return list(books)


def cat(library: list[str] = use(stocked)) -> str:
    return library[0]


def loose(**kwargs: int) -> int:
    return len(kwargs)


def spread(*items: int) -> int:
    return len(items)


def test_typo(n: int = use(boom), member: str = use(cat, membr="Emma")) -> None:
    got = member
    assert got == "Dune"


def test_loose(n: int = use(loose, more=1)) -> None:
    got = n
    assert got == 1


def test_star(n: int = use(spread, items=1)) -> None:
    got = n
    assert got == 0


def test_member(member: str, seen: str) -> None:
    got = member
    assert got == seen


typo = case(test_member, member=use(cat, library=use(stocked, book=("Emma",))), seen="Emma")
