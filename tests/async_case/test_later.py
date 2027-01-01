from own import Books, log
from purba import use


async def shop() -> str:
    log("shop")
    return "shop"


async def test_later(shop: str = use(shop), books: list[str] = use(Books)) -> None:
    books.append(shop)
    log("test")
    assert books == ["a", "shop"]
    assert len(books) == 2
    assert books[-1] == "b"
