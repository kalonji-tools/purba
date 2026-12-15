from purba import use


def stocked(books: tuple[str, ...] = ("Dune",)) -> list[str]:
    return list(books)


# purba: suppress[value-by-position] no use(…) gives a value by position
def test_keyed(library: list[str] = use(stocked, books=("Emma",))) -> None:
    got = library
    assert got == ["Emma"]
