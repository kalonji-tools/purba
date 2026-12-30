import tempfile
from pathlib import Path

from shop.printer import render


def test_an_export_gives_one_page() -> None:
    here = Path(tempfile.gettempdir())
    page = render(here)
    assert page == "1 page"
