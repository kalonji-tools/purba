"""Each of the two refusals of cases, `default-with-cases` and `same-inputs`, alone, suppressed, and
suppressed where nothing breaks it."""

from __future__ import annotations

from cases import case, use


class Library:
    def __init__(self, books: tuple[str, ...]) -> None:
        self.books = list(books)


def stocked(books: tuple[str, ...] = ("Dune", "Emma", "Ubik")) -> Library:
    return Library(books)


def test_keep(expected: int, library: Library, keep: int = 2) -> None:
    library.books = library.books[:keep]
    assert len(library.books) == expected, f"{len(library.books)} books"


keep_given = case(test_keep, expected=2, library=use(stocked), keep=2)
keep_left_out = case(test_keep, expected=2, library=use(stocked))


# purba: suppress[default-with-cases] the probe leaves keep out on purpose
def test_keep_quiet(expected: int, library: Library, keep: int = 2) -> None:
    library.books = library.books[:keep]
    assert len(library.books) == expected, f"{len(library.books)} books"


quiet_given = case(test_keep_quiet, expected=2, library=use(stocked), keep=2)
quiet_left_out = case(test_keep_quiet, expected=2, library=use(stocked))


def test_count(expected: int, library: Library) -> None:
    library.books.append("Emma")
    assert len(library.books) == expected, f"{len(library.books)} books"


four = case(test_count, expected=4, library=use(stocked))
four_again = case(test_count, library=use( stocked ), expected=4)  # same tree: order, spacing
four_spelled = case(test_count, expected=4, library=use(stocked, books=("Dune", "Emma", "Ubik")))
four_third = case(test_count, expected=4, library=use(stocked))  # names the first, four


# purba: suppress[same-inputs] the probe runs a copy on purpose
def test_count_quiet(expected: int, library: Library) -> None:
    library.books.append("Emma")
    assert len(library.books) == expected, f"{len(library.books)} books"


copy = case(test_count_quiet, expected=4, library=use(stocked))
copy_again = case(test_count_quiet, expected=4, library=use(stocked))


# purba: suppress[same-inputs] nothing here repeats
def test_count_unused(expected: int, library: Library) -> None:
    library.books.append("Emma")
    assert len(library.books) == expected, f"{len(library.books)} books"


only = case(test_count_unused, expected=4, library=use(stocked))
