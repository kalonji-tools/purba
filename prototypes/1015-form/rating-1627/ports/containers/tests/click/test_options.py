"""Port of the one test of click's tests/test_options.py, L782-L796 (BSD-3-Clause, pallets/click@e38188e9)."""

from typing import cast

import click

from cases import case


def test_intrange_default_help_text(type: click.IntRange, expect: str) -> None:
    option = click.Option(["--num"], type=type, show_default=True, default=2)
    context = click.Context(click.Command("test"))
    # cast: get_help_record is typed `| None` (hidden options); a None still raises here, as in the original.
    result = cast(tuple[str, str], option.get_help_record(context))[1]
    assert option.get_help_extra(context) == {"default": "2", "range": expect}
    assert expect in result


closed = case(test_intrange_default_help_text, type=click.IntRange(1, 32), expect="1<=x<=32")
open_ends = case(
    test_intrange_default_help_text,
    type=click.IntRange(1, 32, min_open=True, max_open=True),
    expect="1<x<32",
)
min_only = case(test_intrange_default_help_text, type=click.IntRange(1), expect="x>=1")
max_only = case(test_intrange_default_help_text, type=click.IntRange(max=32), expect="x<=32")
