"""The fixtures of the candidates of #1427: `stocked` has an input a case may set, and `cat` uses
`stocked`."""

from __future__ import annotations

from cases import use
from lending import Library, Member


def stocked(books: tuple[str, ...] = ("Emma",)) -> Library:
    library = Library()
    library.stock(*books)
    return library


def cat(library: Library = use(stocked)) -> Member:
    return library.join("cat")
