"""The two fixtures that loguru's tests/conftest.py gives test_add_option_format.py, copied as they are (MIT, Delgan/loguru@28349be).
Below them, the one fixture that platformdirs' tests/conftest.py gives its test (MIT)."""

from __future__ import annotations

import loguru
import pytest


@pytest.fixture(autouse=True)
def reset_logger():
    def reset():
        loguru.logger.remove()
        loguru.logger.__init__(
            loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
        )
        loguru._logger.context.set({})

    reset()
    yield
    reset()


@pytest.fixture
def writer():
    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    w.clear = lambda: w.written.clear()

    return w


# platformdirs tests/conftest.py at ce1f58f8d95607244e66ba21531e47fe5bcb7db1, cut to the one fixture
# that the test uses (L17-L32).

import os
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from pytest_mock import MockerFixture


@pytest.fixture
def root_owned_paths(tmp_path: Path, mocker: MockerFixture) -> set[Path]:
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

    mocker.patch.object(os, "lstat", autospec=True, side_effect=lstat)
    return foreign
