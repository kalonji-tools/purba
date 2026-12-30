from collections.abc import Iterator

import oxitest as oxi

from shop.shelf import Shelf


@oxi.fixture(lifetime="function")
def shelf() -> Iterator[Shelf]:
    shelf = Shelf()
    yield shelf
    shelf.close()
