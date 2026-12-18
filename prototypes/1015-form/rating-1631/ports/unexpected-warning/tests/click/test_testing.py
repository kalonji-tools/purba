"""The two tests of click's tests/test_testing.py, L572-L586 (BSD-3-Clause,
pallets/click@e38188e9)."""

import os
import tempfile
from pathlib import Path

from click.testing import CliRunner

from cases import use


def tmp_path() -> Path:
    return Path(tempfile.mkdtemp())


# purba: suppress[unexpected-warning] isolated_filesystem is deprecated since click 8.5; the original ignores its DeprecationWarning
def test_isolated_runner(runner=use(CliRunner)):
    with runner.isolated_filesystem() as d:
        existed = os.path.exists(d)

    assert existed is True
    assert not os.path.exists(d)


# purba: suppress[unexpected-warning] isolated_filesystem is deprecated since click 8.5; the original ignores its DeprecationWarning
def test_isolated_runner_custom_tempdir(runner=use(CliRunner), tmp_path=use(tmp_path)):
    with runner.isolated_filesystem(temp_dir=tmp_path) as d:
        assert os.path.exists(d) is True

    assert os.path.exists(d) is True
