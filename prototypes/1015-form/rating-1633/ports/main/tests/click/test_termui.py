"""Port of test_progressbar_format_progress_line_with_show_func of click's tests/test_termui.py, with
the helper it calls (BSD-3-Clause, pallets/click@e38188e9) and the fixture `runner` of click's
tests/conftest.py (BSD-3-Clause, pallets/click@656c391b)."""

import click
from cases import case, use
from click.testing import CliRunner


def runner() -> CliRunner:
    return CliRunner()


def _create_progress(length=10, **kwargs):
    progress = click.progressbar(tuple(range(length)))
    for key, value in kwargs.items():
        setattr(progress, key, value)
    return progress


# The original's `if test_item:` went one way in each case: each way is a test of its own.
def test_progressbar_format_progress_line_with_show_func(runner: CliRunner, test_item: str) -> None:
    def item_show_func(item):
        return item

    with _create_progress(
        item_show_func=item_show_func, current_item=test_item
    ) as progress:
        assert progress.format_progress_line().endswith(test_item)


item_test = case(
    test_progressbar_format_progress_line_with_show_func, runner=use(runner), test_item="test"
)


def test_progressbar_format_progress_line_with_show_func_of_none(
    runner: CliRunner, test_item: None
) -> None:
    def item_show_func(item):
        return item

    with _create_progress(
        item_show_func=item_show_func, current_item=test_item
    ) as progress:
        assert progress.format_progress_line().endswith(progress.format_pct())


item_none = case(
    test_progressbar_format_progress_line_with_show_func_of_none,
    runner=use(runner),
    test_item=None,
)
