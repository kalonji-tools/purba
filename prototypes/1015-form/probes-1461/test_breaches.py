"""Each of the six named checks of stocks and files, seeded once, and the suppressions of three."""

import os
import tempfile
from pathlib import Path

from cases import Checkpoints, Fingerprints, case, use

HOME = Path(tempfile.gettempdir())  # the runner's own, read at import


class Store(Checkpoints[Path, str], Fingerprints[Path]):
    """A text file outside the tree, put back by `restore`."""

    path = HOME / "probe-1461-store.txt"

    def __init__(self, mode: str = "keep") -> None:
        self.mode = mode

    def open(self) -> Path:
        if not self.path.exists():
            self.path.write_text("seed")
        return self.path

    def checkpoint(self, value: Path, /) -> str:
        return value.read_text()

    def restore(self, value: Path, mark: str, /) -> None:
        value.write_text(mark)

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


class Leaky(Store):
    """Its `restore` puts nothing back."""

    path = HOME / "probe-1461-leaky.txt"

    def restore(self, value: Path, mark: str, /) -> None:
        pass


class NoPrints(Checkpoints[Path, str]):
    """No `Fingerprints`."""

    def open(self) -> Path:
        return HOME / "probe-1461-noprints.txt"

    def checkpoint(self, value: Path, /) -> str:
        return ""

    def restore(self, value: Path, mark: str, /) -> None:
        pass


def grow(path: Path) -> str:
    path.write_text(path.read_text() + "!")
    return path.read_text()


def test_no_prints(store: Path = use(NoPrints)) -> None:
    name = store.name
    assert name == "probe-1461-noprints.txt"


def test_reading_writes(store: Path = use(Store)) -> None:
    store.write_text("a")
    assert grow(store) == "a!"


def test_left_changed(store: Path = use(Leaky)) -> None:
    store.write_text("changed")
    assert store.read_text() == "changed"


def test_sets_stock(store: Path = use(Store)) -> None:
    store.write_text("b")
    assert store.read_text() == "b"


sets_mode = case(test_sets_stock, store=use(Store, mode="drop"))


# purba: suppress[stock-parameter-set] the probe sets the mode on purpose
def test_sets_stock_quiet(store: Path = use(Store)) -> None:
    store.write_text("c")
    assert store.read_text() == "c"


sets_mode_quiet = case(test_sets_stock_quiet, store=use(Store, mode="drop"))


def test_locked_dir() -> None:
    locked = Path(tempfile.mkdtemp()) / "locked"
    locked.mkdir()
    (locked / "f").write_text("x")
    locked.chmod(0o500)
    assert len(os.listdir(locked)) == 1


def test_writes_tree() -> None:
    Path("probe-1461-left.txt").write_text("x")
    assert Path("probe-1461-left.txt").read_text() == "x"


# purba: suppress[file-left-in-tree] the probe leaves this file on purpose
def test_writes_tree_quiet() -> None:
    Path("probe-1461-quiet.txt").write_text("x")
    assert Path("probe-1461-quiet.txt").read_text() == "x"


# purba: suppress[temporary-directory-left] nothing here breaks it
def test_unused() -> None:
    total = 1 + 1
    assert total == 2


# purba: suppress[stock-left-changed] a check that is never suppressed
# purba: suppress[file-left-in-tree]
# purba: suppress[tree-moved] no such check
def test_bad_suppressions() -> None:
    total = 1 + 1
    assert total == 2
