"""Port of the one test of click's tests/test_options.py, L782-L796 (BSD-3-Clause, pallets/click@e38188e9)."""

import click

from cases import case


def test_intrange_default_help_text(type: click.IntRange, expect: str) -> None:
    option = click.Option(["--num"], type=type, show_default=True, default=2)
    context = click.Context(click.Command("test"))
    extra = option.get_help_extra(context)
    record = option.get_help_record(context)
    assert set(extra) == {"default", "range"}
    assert extra.get("default") == "2"
    assert extra.get("range") == expect
    assert record is not None
    assert expect in record[1]


both_closed = case(test_intrange_default_help_text, type=click.IntRange(1, 32), expect="1<=x<=32")
both_open = case(
    test_intrange_default_help_text,
    type=click.IntRange(1, 32, min_open=True, max_open=True),
    expect="1<x<32",
)
min_only = case(test_intrange_default_help_text, type=click.IntRange(1), expect="x>=1")
max_only = case(test_intrange_default_help_text, type=click.IntRange(max=32), expect="x<=32")
