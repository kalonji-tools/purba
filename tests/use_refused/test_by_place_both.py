from purba import case, use


def stocked(books: tuple[str, ...] = ("Dune",)) -> list[str]:
    return list(books)


def cat(library: list[str] = use(stocked)) -> str:
    return library[0]


# purba: suppress[value-by-position] the case and its use(…) both give by place
def test_member(member: str, seen: str) -> None:
    got = member
    assert got == seen


moby = case(test_member, use(cat, library=use(stocked, ("Moby",))), "Moby")


# purba: suppress[value-by-position] the act raises after the build
def test_raises(library: list[str] = use(stocked, ("Emma",))) -> None:
    got = int(library[0])
    assert got == 0


# purba: suppress[value-by-position] a key that cat does not take blocks the case
def test_blocked(member: str, seen: str) -> None:
    got = member
    assert got == seen


typo = case(test_blocked, member=use(cat, use(stocked, ("Emma",)), membr=1), seen="Emma")
