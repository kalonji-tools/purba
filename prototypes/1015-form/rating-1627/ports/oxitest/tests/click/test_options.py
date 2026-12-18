"""Port of the one test of click's tests/test_options.py, L782-L796 (BSD-3-Clause, pallets/click@e38188e9)."""

from dataclasses import dataclass

import click
import oxitest


@dataclass(frozen=True)
class RangeCase:
    type: click.IntRange
    expect: str


@oxitest.parametrize(
    closed=RangeCase(type=click.IntRange(1, 32), expect="1<=x<=32"),
    open=RangeCase(
        type=click.IntRange(1, 32, min_open=True, max_open=True), expect="1<x<32"
    ),
    min_only=RangeCase(type=click.IntRange(1), expect="x>=1"),
    max_only=RangeCase(type=click.IntRange(max=32), expect="x<=32"),
)
def test_intrange_default_help_text(type: click.IntRange, expect: str) -> None:
    option = click.Option(["--num"], type=type, show_default=True, default=2)
    context = click.Context(click.Command("test"))
    assert option.get_help_extra(context) == {"default": "2", "range": expect}, (
        "help extra must show the default and the range"
    )
    record = option.get_help_record(context)
    assert record is not None, "an option that is not hidden has a help record"
    result = record[1]
    assert expect in result, "the help text must contain the range"
