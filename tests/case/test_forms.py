from purba import case, use


def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> list[str]:
    return list(books)


def empty() -> list[str]:
    return []


# The member reads the books of the library that it got. Its parameter has the
# name of an input of the test, so a key of a case that reached it would show.
def cat(library: list[str] = use(stocked)) -> str:
    return ",".join(library)


def test_lend(member: str, library: list[str], want: tuple[str, list[str]]) -> None:
    got = (member, library)
    assert got == want


other = case(test_lend, member=use(cat), library=use(empty), want=("Dune,Emma", []))
few = case(
    test_lend,
    member=use(cat),
    library=use(stocked, books=("Dune",)),
    want=("Dune", ["Dune"]),
)


def test_member(member: str, seen: str) -> None:
    got = member
    assert got == seen


deep = case(test_member, member=use(cat, library=use(stocked, books=("Emma",))), seen="Emma")
