from pathlib import Path

from purba import case, use


def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> list[str]:
    Path("called").touch()
    return list(books)


def cat(library: list[str] = use(stocked, books=("Emma",))) -> str:
    return ",".join(library)


def test_lend(member: str, library: list[str]) -> None:
    got = (member, library)
    assert got == ("Emma", ["Emma"])


few = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))


def test_solo(member: str = use(cat), library: list[str] = use(stocked, books=("Dune",))) -> None:
    got = (member, library)
    assert got == ("Emma", ["Emma"])
