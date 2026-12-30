class Shelf:
    """The books on a shelf, and who has each book that is out."""

    def __init__(self) -> None:
        self.books = ["Emma", "Ulysses"]
        self.out: dict[str, str] = {}

    def lend(self, book: str, who: str) -> None:
        self.books.remove(book)
        self.out[book] = who

    def close(self) -> None:
        """Takes each book back."""
        for book in self.out:
            del self.out[book]
            self.books.append(book)
