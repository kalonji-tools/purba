from purba import case, use


def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> list[str]:
    return list(books)


def empty() -> list[str]:
    return []


def cat(library: list[str] = use(stocked, books=("Emma",))) -> str:
    return ",".join(library)


def test_lend(member: str, library: list[str], want: tuple[str, list[str]]) -> None:
    got = (member, library)
    assert got == want


# The case replaces the default of cat, whose key still sets stocked.
kept = case(
    test_lend,
    member=use(cat, library=use(empty)),
    library=use(stocked),
    want=("", ["Emma"]),
)
