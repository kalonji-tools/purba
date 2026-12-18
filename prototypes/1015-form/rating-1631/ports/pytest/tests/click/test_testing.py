"""The two tests of click's tests/test_testing.py, L572-L586 (BSD-3-Clause,
pallets/click@e38188e9)."""

import os

import pytest


@pytest.mark.filterwarnings("ignore:'isolated_filesystem':DeprecationWarning")
def test_isolated_runner(runner):
    with runner.isolated_filesystem() as d:
        assert os.path.exists(d)

    assert not os.path.exists(d)


@pytest.mark.filterwarnings("ignore:'isolated_filesystem':DeprecationWarning")
def test_isolated_runner_custom_tempdir(runner, tmp_path):
    with runner.isolated_filesystem(temp_dir=tmp_path) as d:
        assert os.path.exists(d)

    assert os.path.exists(d)
    os.rmdir(d)
