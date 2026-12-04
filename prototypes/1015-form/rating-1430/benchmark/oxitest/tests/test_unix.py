# platformdirs tests/test_unix.py at ce1f58f8d95607244e66ba21531e47fe5bcb7db1 (MIT), ported to
# oxitest: one test (L2391-L2406), the fixture its cases set (`uid`, L2632-L2637), and the file's
# autouse fixture (L33-L38).
from __future__ import annotations

import importlib
import os
import stat
import sys
import typing
from dataclasses import dataclass
from pathlib import Path  # at run time: oxitest resolves `Fixture[Path]` from the annotation
from unittest.mock import create_autospec

import oxitest as oxi
from oxitest import Patcher

from platformdirs import unix
from platformdirs.unix import Unix

if typing.TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    # Both checkers reject oxitest's `Fixture[T]` and `FixtureRef[T]` (see NOTES.md), so they
    # see what the two claim to mean; oxitest still reads its own at run time.
    type Fixture[T] = T
    type FixtureRef[T] = Callable[..., T]
else:
    from oxitest import Fixture, FixtureRef


@oxi.fixture(lifetime="function", autouse=True)
def _reload_after_test() -> Iterator[None]:
    # The warnings are emitted once per process, so start every test from a fresh module.
    yield
    importlib.reload(sys.modules["platformdirs._runtime"])
    importlib.reload(unix)


# pytest's one `uid` fixture reads its value from `request.param` (indirect=True). oxitest has no
# such input, so each value is its own fixture, and a case names one through a FixtureRef field.
def _patch_geteuid(patch: Patcher, value: int) -> int:
    for module in (unix, sys.modules["platformdirs._runtime"]):
        patch.setattr(module, "geteuid", create_autospec(os.geteuid, return_value=value))
    return value


@oxi.fixture(lifetime="function")
def uid_root(patch: Patcher) -> int:
    return _patch_geteuid(patch, 0)


@oxi.fixture(lifetime="function")
def uid_user(patch: Patcher) -> int:
    return _patch_geteuid(patch, 1000)


@dataclass
class PlaceCase:
    kind: str
    uid: FixtureRef[int]


@oxi.mark.skip(when=sys.platform == "win32", reason="Windows ignores POSIX mode bits")
@oxi.parametrize(config=oxi.partial(PlaceCase, kind="config"), data=oxi.partial(PlaceCase, kind="data"))
@oxi.parametrize(root=oxi.partial(PlaceCase, uid=uid_root), user=oxi.partial(PlaceCase, uid=uid_user))
@oxi.arrange("root_owned_paths")
def test_place_file_with_use_site_for_root_keeps_site_dir_readable(
    patch: Patcher, tmp_path: Fixture[Path], uid: Fixture[int], kind: str
) -> None:
    patch.setenv(f"XDG_{kind.upper()}_HOME", str(tmp_path / "user"))
    patch.setenv(f"XDG_{kind.upper()}_DIRS", str(tmp_path / "site"))
    getattr(Unix(appname="foo", use_site_for_root=True), f"place_{kind}_file")("sub/app.toml")
    (reference := tmp_path / "reference").mkdir(mode=0o755)
    expected: typing.Final[int] = {0: stat.S_IMODE(reference.stat().st_mode), 1000: 0o700}[uid]
    created: typing.Final[Iterator[Path]] = (tmp_path / {0: "site", 1000: "user"}[uid]).rglob("*")
    assert {path.name: oct(stat.S_IMODE(path.stat().st_mode)) for path in created} == dict.fromkeys(
        ["foo", "sub"], oct(expected)
    ), f"uid {uid} places the {kind} file's new dirs with mode {oct(expected)}"
