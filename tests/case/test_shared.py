from purba import case, use

CALLS: list[int] = []


def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> list[str]:
    CALLS.append(1)
    return list(books)


def cat(library: list[str] = use(stocked)) -> list[str]:
    return library


# The value that a case sets holds for the whole case, so the test and cat
# share the one library that one call of stocked built.
def test_one(member: list[str], library: list[str]) -> None:
    got = (member is library, len(CALLS))
    assert got == (True, 1)


few = case(test_one, member=use(cat), library=use(stocked, books=("Dune",)))
