"""The fixture of click's tests/conftest.py that the test takes (BSD-3-Clause,
pallets/click@e38188e9)."""

import pytest

from click.testing import CliRunner


@pytest.fixture(scope="function")
def runner(request):
    return CliRunner()
