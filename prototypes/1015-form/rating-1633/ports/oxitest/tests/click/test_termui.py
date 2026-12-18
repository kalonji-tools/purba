"""test_progressbar_format_progress_line_with_show_func of click's tests/test_termui.py,
ported to oxitest, with the part of its helper ``_create_progress`` that it uses."""

from dataclasses import dataclass

import click
import oxitest as oxi


# setattr, as in click's helper: the cases put a str item on a bar of ints.
def _create_progress(**kwargs: object):
    progress = click.progressbar(tuple(range(10)))
    for key, value in kwargs.items():
        setattr(progress, key, value)
    return progress


@dataclass(frozen=True)
class ItemCase:
    test_item: str | None


@oxi.parametrize(
    item=ItemCase(test_item="test"),
    no_item=ItemCase(test_item=None),
)
def test_progressbar_format_progress_line_with_show_func(test_item: str | None) -> None:
    def item_show_func(item: str | None) -> str | None:
        return item

    with _create_progress(item_show_func=item_show_func, current_item=test_item) as progress:
        if test_item:
            assert progress.format_progress_line().endswith(test_item), (
                "the line ends with what item_show_func returns for the current item"
            )
        else:
            assert progress.format_progress_line().endswith(progress.format_pct()), (
                "with no item to show, the line ends with the percentage"
            )
