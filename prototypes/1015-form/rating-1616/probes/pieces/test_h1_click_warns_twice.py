import click
from cases import warns
from click.testing import CliRunner

# H1: click gives the same warning twice; each warning that matched is the expected one


@click.command()
@click.option("--foo", "target")
@click.argument("target")
def cli(target):
    click.echo(target, nl=False)


def test_argument_sharing_param_name_warning():
    runner = CliRunner()
    with warns(UserWarning, match="'target' is used by an argument"):
        result = runner.invoke(cli, ["--foo", "from_option", "from_argument"])
    assert result.output == "from_argument"
    assert result.exit_code == 0
