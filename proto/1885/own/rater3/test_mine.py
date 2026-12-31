from shop.report import write_report


def test_writes_the_report() -> None:
    written = write_report("/dev/full", "12 pens sold")
    assert written == 12
