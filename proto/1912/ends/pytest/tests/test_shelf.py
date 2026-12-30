import pytest

from shop.shelf import Shelf


@pytest.fixture
def shelf():
    shelf = Shelf()
    yield shelf
    shelf.close()


def test_a_new_shelf_has_two_books(shelf):
    count = len(shelf.books)
    assert count == 2


def test_a_lent_book_is_out(shelf):
    shelf.lend("Emma", "Ann")
    assert shelf.out == {"Emma": "Ann"}
