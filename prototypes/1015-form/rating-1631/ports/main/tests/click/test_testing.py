"""The two tests of click's tests/test_testing.py, L572-L586 (BSD-3-Clause,
pallets/click@e38188e9)."""

import os
import tempfile
from pathlib import Path

from cases import use
from click.testing import CliRunner


def runner():
    return CliRunner()


def tmp_path():
    return Path(tempfile.mkdtemp())


def test_isolated_runner(runner=use(runner)):
    with runner.isolated_filesystem() as d:
        existed = os.path.exists(d)

    assert existed is True
    assert not os.path.exists(d)


def test_isolated_runner_custom_tempdir(runner=use(runner), tmp_path=use(tmp_path)):
    with runner.isolated_filesystem(temp_dir=tmp_path) as d:
        assert os.path.exists(d) is True

    assert os.path.exists(d) is True
