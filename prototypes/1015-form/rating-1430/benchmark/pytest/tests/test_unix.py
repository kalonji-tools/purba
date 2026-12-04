# platformdirs tests/test_unix.py at ce1f58f8d95607244e66ba21531e47fe5bcb7db1, cut to one test
# (L2391-L2406), the fixture it sets (`uid`, L2632-L2637), and the file's autouse fixture (L33-L38).
from __future__ import annotations

import importlib
import stat
import sys
import typing
from pathlib import Path

import pytest

from platformdirs import unix
from platformdirs.unix import Unix

if typing.TYPE_CHECKING:
    from collections.abc import Iterator

    from pytest_mock import MockerFixture


@pytest.fixture(autouse=True)
def _reload_after_test() -> typing.Iterator[None]:
    # The warnings are emitted once per process, so start every test from a fresh module.
    yield
    importlib.reload(sys.modules["platformdirs._runtime"])
    importlib.reload(unix)


@pytest.mark.skipif(sys.platform == "win32", reason="Windows ignores POSIX mode bits")
@pytest.mark.parametrize("uid", [pytest.param(0, id="root"), pytest.param(1000, id="user")], indirect=True)
@pytest.mark.parametrize("kind", ["config", "data"])
@pytest.mark.usefixtures("root_owned_paths")
def test_place_file_with_use_site_for_root_keeps_site_dir_readable(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, uid: int, kind: str
) -> None:
    monkeypatch.setenv(f"XDG_{kind.upper()}_HOME", str(tmp_path / "user"))
    monkeypatch.setenv(f"XDG_{kind.upper()}_DIRS", str(tmp_path / "site"))
    getattr(Unix(appname="foo", use_site_for_root=True), f"place_{kind}_file")("sub/app.toml")
    (reference := tmp_path / "reference").mkdir(mode=0o755)
    expected: typing.Final[int] = {0: stat.S_IMODE(reference.stat().st_mode), 1000: 0o700}[uid]
    created: typing.Final[Iterator[Path]] = (tmp_path / {0: "site", 1000: "user"}[uid]).rglob("*")
    assert {path.name: oct(stat.S_IMODE(path.stat().st_mode)) for path in created} == dict.fromkeys(
        ["foo", "sub"], oct(expected)
    )


@pytest.fixture
def uid(request: pytest.FixtureRequest, mocker: MockerFixture) -> int:
    value: typing.Final[int] = typing.cast("int", request.param)
    mocker.patch("platformdirs.unix.geteuid", return_value=value, autospec=True)
    mocker.patch("platformdirs._runtime.geteuid", return_value=value, autospec=True)
    return value
