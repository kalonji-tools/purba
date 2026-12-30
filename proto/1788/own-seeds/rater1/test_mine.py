import tempfile
from pathlib import Path

from shop.post import Office


def test_a_letter_costs_a_stamp() -> None:
    here = Path(tempfile.gettempdir())
    office = Office(here)
    office.post("hello")
    assert office.stamps == 2


def test_an_office_with_stamps_posts() -> None:
    here = Path(tempfile.gettempdir())
    office = Office(here)
    assert office.stamps == 3
    assert office.post("hello") == "posted"
