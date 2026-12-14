from purba import use


def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> list[str]:
    return list(books)


def cat(library: list[str] = use(stocked)) -> str:
    return ",".join(library)


def test_lend(member: str = use(cat), library: list[str] = use(stocked, books=("Dune",))) -> None:
    got = (member, library)
    assert got == ("Dune", ["Dune"])


def shelf(library: list[str] = use(stocked, books=("Emma",))) -> list[str]:
    return library


def reader(books: list[str] = use(shelf)) -> str:
    return ",".join(books)


# Two fixtures reach the one use(…) in the default of shelf, which sets stocked once.
def test_once(books: list[str] = use(shelf), seen: str = use(reader)) -> None:
    got = (books, seen)
    assert got == (["Emma"], "Emma")
