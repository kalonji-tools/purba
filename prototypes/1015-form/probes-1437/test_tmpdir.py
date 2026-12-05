"""Items 5 and 6 of #1437: each case runs with a temporary directory of its own, which the runner
removes after the case. Each case logs where its file landed, to PROBE_1437_DIR, for check.sh."""

from __future__ import annotations

import os
import tempfile
from pathlib import Path

from cases import case, use


def temp_db() -> Path:
    return Path(tempfile.mkstemp(suffix=".db")[1])


def logged(path: Path) -> Path:
    with open(Path(os.environ["PROBE_1437_DIR"]) / "tmpdirs.log", "a") as log:
        log.write(f"{path}\n")
    return path


def test_temp_db(db: Path = use(temp_db)) -> None:
    """one PASS, two PASS: the file lands in a folder the runner made for this case alone."""
    where = logged(db).parent
    assert (where == Path(os.environ["TMPDIR"])) is True
    assert where.name.startswith("case-") is True


one = case(test_temp_db)
two = case(test_temp_db)


def test_a_folder_that_will_not_go() -> None:
    """FAIL: its check holds; the runner cannot remove the folder. Says "could not be removed, and
    is kept: PermissionError" """
    locked = Path(tempfile.mkdtemp())
    (locked / "inside").write_text("x")
    logged(locked).chmod(0o500)
    assert locked.exists() is True
