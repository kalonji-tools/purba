"""The fixture of click's tests/conftest.py that the tests take (BSD-3-Clause,
pallets/click@e38188e9), ported to oxitest."""

import oxitest as oxi

from click.testing import CliRunner


@oxi.fixture(lifetime="function")
def runner() -> CliRunner:
    return CliRunner()
