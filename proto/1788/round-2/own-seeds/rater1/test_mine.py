import tempfile
from pathlib import Path

from shop.cache import Cache


def test_a_closed_cache_says_so() -> None:
    here = Path(tempfile.gettempdir())
    cache = Cache(here)
    said = cache.close()
    assert said == "closed"


def test_a_cache_gives_a_price_and_closes() -> None:
    here = Path(tempfile.gettempdir())
    cache = Cache(here)
    assert cache.price() == "7"
    assert cache.close() == "closed"
