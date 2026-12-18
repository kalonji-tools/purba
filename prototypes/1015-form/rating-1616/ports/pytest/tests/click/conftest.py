"""The fixture of click's tests/conftest.py that the test takes (BSD-3-Clause,
pallets/click@656c391b)."""

import pytest

from click.testing import CliRunner


@pytest.fixture(scope="function")
def runner(request):
    return CliRunner()
