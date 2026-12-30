from pathlib import Path

from shop.printer import render


def test_an_export_gives_one_page(tmp_path: Path) -> None:
    here = tmp_path
    page = render(here)
    assert page == "1 page"
