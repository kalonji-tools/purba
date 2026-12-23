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


# Its parameters are far from the key, so the line names each.
def grid(rows: int = 1, cols: int = 1) -> int:
    return rows * cols


def test_wide(n: int = use(grid, width=2)) -> None:
    got = n
    assert got == 1


# authr is one edit from author, all that five letters allow, and athr is two
# edits, past the one that four letters allow.
def entry(title: str = "", author: str = "") -> str:
    return title + author


def test_cutoff(s: str = use(entry, authr="Le Guin")) -> None:
    got = s
    assert got == "Le Guin"


def test_below(s: str = use(entry, athr="Le Guin")) -> None:
    got = s
    assert got == "Le Guin"


def db(user2: str = "", user3: str = "", user1: str = "") -> str:
    return user2 + user3 + user1


def test_tie(s: str = use(db, user4="d")) -> None:
    got = s
    assert got == "d"
