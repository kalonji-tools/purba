import tempfile
from pathlib import Path

from shop.release import Release, pack


def test_an_install_writes_each_file() -> None:
    here = Path(tempfile.gettempdir())
    count = Release(pack(), here).install()
    assert count == 3


def test_a_release_lists_and_installs_its_files() -> None:
    here = Path(tempfile.gettempdir())
    release = Release(pack(), here)
    assert len(release.names()) == 3
    assert release.install() == 3
