import tempfile
from pathlib import Path

from shop.theme import Front, install


def test_an_installed_theme_has_a_sheet() -> None:
    here = Path(tempfile.gettempdir())
    sheet = install(here)
    assert sheet.name == "site.css"


def test_a_front_has_a_title_and_a_style() -> None:
    here = Path(tempfile.gettempdir())
    front = Front(here)
    assert front.title() == "Shop"
    assert front.style() == "body {}"
