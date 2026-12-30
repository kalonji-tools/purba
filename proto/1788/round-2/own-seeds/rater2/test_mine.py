import tempfile
from pathlib import Path

from shop.toolbox import Toolbox


def test_a_toolbox_knows_its_version() -> None:
    here = Path(tempfile.gettempdir())
    version = Toolbox(here).version()
    assert version == "1.2"


def test_a_toolbox_lists_its_tools() -> None:
    here = Path(tempfile.gettempdir())
    box = Toolbox(here)
    assert "tools/bin/saw" in box.names()
    assert box.version() == "1.2"
