from pathlib import Path

from shop.vault import seal


def test_a_sealed_box_keeps_its_name(tmp_path: Path) -> None:
    here = tmp_path
    box = seal(here, "vault")
    assert box.name == "vault"
