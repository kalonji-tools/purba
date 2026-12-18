"""The fixture of click's tests/conftest.py that the test takes (BSD-3-Clause,
pallets/click@656c391b)."""

import oxitest as oxi
from click.testing import CliRunner


@oxi.fixture(lifetime="function")
def runner() -> CliRunner:
    return CliRunner()
