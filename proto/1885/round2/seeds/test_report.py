from shop.report import sold, write_report


def test_writes_the_report() -> None:
    written = write_report("/dev/full", "12 pens sold")
    assert written == 12


def test_says_what_was_sold() -> None:
    line = sold(12, "pens")
    assert line == "12 pens sold"
