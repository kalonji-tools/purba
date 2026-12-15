import threading

from purba import case, use


def stocked(books: tuple[str, ...] = ("Dune",)) -> list[str]:
    return list(books)


def cat(library: list[str] = use(stocked)) -> str:
    return library[0]


def pair(a: int = 1, b: int = 2) -> int:
    return a + b


def first(a: int = 1, /) -> int:
    return a


# purba: suppress[value-by-position] stocked takes its books by place
def test_default(library: list[str] = use(stocked, ("Emma",))) -> None:
    got = library
    assert got == ["Emma"]


# purba: suppress[value-by-position] a key keeps its value
def test_key_wins(n: int = use(pair, 3, a=10)) -> None:
    got = n
    assert got == 12


# A thread alive at the first expectation makes a replay read the second one.
# purba: suppress[value-by-position] a replay builds the value again
def test_replayed(library: list[str] = use(stocked, ("Emma",))) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = library
    assert got == ["Emma"]
    assert got == ["Dune"]


# purba: suppress[value-by-position] a positional-only parameter has no key
def test_first(n: int = use(first, 5)) -> None:
    got = n
    assert got == 5


# purba: suppress[value-by-position] each case gives its book by place
def test_member(member: str, seen: str) -> None:
    got = member
    assert got == seen


emma = case(test_member, member=use(cat, library=use(stocked, ("Emma",))), seen="Emma")
ulysses = case(test_member, member=use(cat, library=use(stocked, ("Ulysses",))), seen="Ulysses")
dune = case(test_member, member=use(cat), seen="Dune")
