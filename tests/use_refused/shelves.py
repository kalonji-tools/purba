from purba import use


def stocked(books: tuple[str, ...] = ("Dune",)) -> list[str]:
    return list(books)


def shelf(library: list[str] = use(stocked, ("Emma",))) -> list[str]:
    return library
