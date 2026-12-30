from purba import Fingerprints, Samples, use
from shop.shelf import Shelf


class Open(Samples[Shelf], Fingerprints[Shelf]):
    def sample(self) -> Shelf:
        return Shelf()

    def discard(self, value: Shelf) -> None:
        value.close()

    def fingerprint(self, value: Shelf) -> str:
        return repr((value.books, value.out))


def test_a_new_shelf_has_two_books(shelf: Shelf = use(Open)) -> None:
    count = len(shelf.books)
    assert count == 2


def test_a_lent_book_is_out(shelf: Shelf = use(Open)) -> None:
    shelf.lend("Emma", "Ann")
    assert shelf.out == {"Emma": "Ann"}
