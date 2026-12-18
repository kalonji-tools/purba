"""The two tests of click's tests/test_testing.py, L572-L586 (BSD-3-Clause,
pallets/click@e38188e9), ported to oxitest."""

import contextlib
import os
import warnings
from collections.abc import Generator

from oxitest import Fixtures, TempDir


@contextlib.contextmanager
def _ignore_isolated_filesystem_deprecation() -> Generator[None]:
    # oxitest has no filterwarnings mark or setting: this is click's
    # `filterwarnings = ["error"]` plus the tests' own ignore mark.
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        warnings.filterwarnings("ignore", "'isolated_filesystem'", DeprecationWarning)
        yield


@_ignore_isolated_filesystem_deprecation()
def test_isolated_runner(fx: Fixtures):
    runner = fx.click.runner
    with runner.isolated_filesystem() as d:
        assert os.path.exists(d), "the isolated directory exists inside the block"

    assert not os.path.exists(d), "the isolated directory is removed after the block"


@_ignore_isolated_filesystem_deprecation()
def test_isolated_runner_custom_tempdir(fx: Fixtures, tmp: TempDir):
    runner = fx.click.runner
    with runner.isolated_filesystem(temp_dir=tmp.path) as d:
        assert os.path.exists(d), "the isolated directory exists inside the block"

    assert os.path.exists(d), "a directory under a custom temp_dir is kept after the block"
    os.rmdir(d)
