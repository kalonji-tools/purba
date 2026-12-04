"""platformdirs' tests/test_unix.py, cut to one test, ported to the form. `root_owned_paths` comes
from platformdirs' tests/conftest.py; `TmpPath` stands in for pytest's `tmp_path`."""

from __future__ import annotations

import os
import shutil
import stat
import sys
import tempfile
import typing
from pathlib import Path
from unittest import mock

from platformdirs.unix import Unix

from cases import Fingerprints, Samples, case, skip_if, use

if typing.TYPE_CHECKING:
    from collections.abc import Iterator


class TmpPath(Samples[Path], Fingerprints[Path]):
    """pytest's `tmp_path`: a fresh directory for each case, removed after it."""

    def sample(self) -> Path:
        return Path(tempfile.mkdtemp())

    def discard(self, value: Path, /) -> None:
        mock.patch.stopall()  # the case's patches are still on; rmtree needs the real os.lstat
        shutil.rmtree(value)

    def fingerprint(self, value: Path, /) -> object:
        return sorted((str(p), p.lstat().st_mode) for p in value.rglob("*"))


def root_owned_paths(tmp_path: Path = use(TmpPath)) -> set[Path]:
    """The conftest's fixture: under `tmp_path`, `os.lstat` reports root as the owner."""
    original_lstat = os.lstat
    foreign: set[Path] = set()

    def lstat(path: str | os.PathLike[str]) -> os.stat_result:
        info = original_lstat(path)
        entry = Path(path)
        if entry in foreign:
            return os.stat_result((*info[:4], info.st_uid or 1, *info[5:]))
        if not (entry.is_relative_to(tmp_path) or tmp_path.is_relative_to(entry)):
            return info
        return os.stat_result((*info[:4], 0, *info[5:]))

    mock.patch.object(os, "lstat", autospec=True, side_effect=lstat).start()
    return foreign


def uid(value: int = 0) -> int:
    """The file's `uid`: the effective user id that platformdirs sees. A case sets `value`."""
    mock.patch("platformdirs.unix.geteuid", return_value=value, autospec=True).start()
    mock.patch("platformdirs._runtime.geteuid", return_value=value, autospec=True).start()
    return value


@skip_if(sys.platform == "win32", "Windows ignores POSIX mode bits")
def test_place_file_with_use_site_for_root_keeps_site_dir_readable(
    kind: str,
    tmp_path: Path = use(TmpPath),
    uid: int = use(uid),
    root_owned: set[Path] = use(root_owned_paths),
) -> None:
    os.environ[f"XDG_{kind.upper()}_HOME"] = str(tmp_path / "user")
    os.environ[f"XDG_{kind.upper()}_DIRS"] = str(tmp_path / "site")
    getattr(Unix(appname="foo", use_site_for_root=True), f"place_{kind}_file")("sub/app.toml")
    (reference := tmp_path / "reference").mkdir(mode=0o755)
    expected: typing.Final[int] = {0: stat.S_IMODE(reference.stat().st_mode), 1000: 0o700}[uid]
    created: typing.Final[Iterator[Path]] = (tmp_path / {0: "site", 1000: "user"}[uid]).rglob("*")
    assert {path.name: stat.S_IMODE(path.stat().st_mode) == expected for path in created} == {
        "foo": True,
        "sub": True,
    }


config_root = case(
    test_place_file_with_use_site_for_root_keeps_site_dir_readable,
    kind="config",
    uid=use(uid, value=0),
)
config_user = case(
    test_place_file_with_use_site_for_root_keeps_site_dir_readable,
    kind="config",
    uid=use(uid, value=1000),
)
data_root = case(
    test_place_file_with_use_site_for_root_keeps_site_dir_readable,
    kind="data",
    uid=use(uid, value=0),
)
data_user = case(
    test_place_file_with_use_site_for_root_keeps_site_dir_readable,
    kind="data",
    uid=use(uid, value=1000),
)
