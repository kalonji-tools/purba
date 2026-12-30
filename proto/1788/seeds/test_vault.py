import tempfile
from pathlib import Path

from shop.vault import seal


def test_a_sealed_box_keeps_its_name() -> None:
    here = Path(tempfile.gettempdir())
    box = seal(here, "vault")
    assert box.name == "vault"
