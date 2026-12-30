from collections.abc import Iterator
from pathlib import Path

import oxitest

from shop.feed import Feed
from shop.ledger import Ledger
from shop.orders import Orders
from shop.site import Site
from shop.till import Till

DATA = Path("data")

fx = oxitest.Fixtures()

@fx.fixture
def orders() -> Iterator[Orders]:
    orders = Orders(DATA / "orders.db")
    yield orders
    orders.run("delete from orders")


@fx.fixture
def site() -> Iterator[Site]:
    site = Site(DATA / "site.json")
    yield site
    site.path.unlink()


@fx.fixture
def feed() -> Iterator[Feed]:
    feed = Feed(DATA / "feed.txt")
    yield feed
    feed.path.unlink()


@fx.fixture
def ledger() -> Iterator[Ledger]:
    ledger = Ledger(DATA / "ledger.txt")
    yield ledger
    ledger.path.with_suffix(".old").unlink(missing_ok=True)


@fx.fixture
def till() -> Iterator[Till]:
    till = Till(DATA / "till.json")
    yield till
    till.path.unlink()
