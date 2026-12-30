from oxitest import Fixture

from shop.shelf import Shelf


def test_a_new_shelf_has_two_books(shelf: Fixture[Shelf]) -> None:
    count = len(shelf.books)
    assert count == 2, "a new shelf has two books"


def test_a_lent_book_is_out(shelf: Fixture[Shelf]) -> None:
    shelf.lend("Emma", "Ann")
    assert shelf.out == {"Emma": "Ann"}, "a lent book is out"
