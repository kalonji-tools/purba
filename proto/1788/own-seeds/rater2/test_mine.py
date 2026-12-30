import tempfile
from pathlib import Path

from shop.theme import Theme, unpack


def test_an_archive_unpacks_its_files() -> None:
    here = Path(tempfile.gettempdir())
    files = unpack(here, "dark")
    assert files == ["colours", "fonts", "icons"]


def test_a_theme_has_a_name_and_a_colour() -> None:
    here = Path(tempfile.gettempdir())
    theme = Theme(here, "dark")
    assert theme.name == "dark"
    assert theme.colour() == "black"
