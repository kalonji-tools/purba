"""Fixtures for the loguru format tests.

Ported from loguru's tests/conftest.py (MIT, Delgan/loguru@28349be). Only
``reset_logger`` is a fixture: it must run around every test without being
asked for, and its teardown must run even when the test fails. The original
``writer`` fixture is a plain class in the test module instead, because
nothing about it needs the runner (see NOTES.md).
"""

from collections.abc import Iterator

import loguru
import loguru._logger
import oxitest as oxi


def _reset() -> None:
    loguru.logger.remove()
    # Re-run the logger's private constructor, exactly as loguru's own conftest
    # does. The public stub declares no __init__, so both checkers object.
    core = loguru._logger.Core()
    loguru.logger.__init__(core, None, 0, False, False, False, False, True, [], {})  # pyright: ignore[reportCallIssue]  # ty: ignore[too-many-positional-arguments]
    loguru._logger.context.set({})


# `Iterator[None]`, not `oxi.Yields[None]`: neither ty nor pyright accepts
# `Yields[...]` as a return annotation (see NOTES.md).
@oxi.fixture(lifetime="function", autouse=True)
def reset_logger() -> Iterator[None]:
    """Give every test a pristine global logger, and leave one behind."""
    _reset()
    yield
    _reset()


# --- platformdirs ------------------------------------------------------------
# platformdirs tests/conftest.py at ce1f58f8d95607244e66ba21531e47fe5bcb7db1, cut to the one fixture
# that test_unix.py uses (L17-L32, MIT). pytest's `mocker` becomes oxitest's Patcher; the mock
# keeps `autospec`, through unittest.mock.

import os  # noqa: E402
from pathlib import Path  # noqa: E402
from unittest.mock import create_autospec  # noqa: E402

from typing import TYPE_CHECKING  # noqa: E402

from oxitest import Patcher, TempDir  # noqa: E402

if TYPE_CHECKING:
    type Fixture[T] = T  # both checkers reject oxitest's `Fixture[T]` (see NOTES.md)
else:
    from oxitest import Fixture


# A TempDir resolved in a fixture is not the test's TempDir, but pytest's `tmp_path` is one
# directory shared by the test and its fixtures. This fixture is that shared directory.
@oxi.fixture(lifetime="function")
def tmp_path(tmp: TempDir) -> Path:
    return tmp.path


@oxi.fixture(lifetime="function")
def root_owned_paths(tmp_path: Fixture[Path], patch: Patcher) -> set[Path]:
    """Report every path on the test's temp dir's chain as owned by root (uid 0)."""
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

    patch.setattr(os, "lstat", create_autospec(original_lstat, side_effect=lstat))
    return foreign
