"""Port of the one test of click's tests/test_options.py, L3927-L3943 (BSD-3-Clause,
pallets/click@656c391b)."""

import click
import oxitest as oxi
from click.testing import CliRunner


def test_argument_sharing_param_name_warning(runner: oxi.Fixture[CliRunner]) -> None:
    """An argument sharing its storage name with an option makes both
    silently overwrite each other's value, which triggers a warning.
    """

    @click.command()
    @click.option("--foo", "target")
    @click.argument("target")
    def cli(target: str) -> None:
        click.echo(target, nl=False)

    with oxi.warns(UserWarning, match="'target' is used by an argument"):
        result = runner.invoke(cli, ["--foo", "from_option", "from_argument"])

    # The value parsed by the option is lost to the argument's.
    assert result.output == "from_argument", "the option's value is lost to the argument's"
    assert result.exit_code == 0, "the command exits cleanly"
