from shop.reader import count, header


def test_reads_the_header() -> None:
    lines = ["name,count", "ink,12", "pen,7"]
    first = header(lines)
    assert first == "name,count"


def test_counts_the_rows() -> None:
    total = count(["name,count", "ink,12"])
    assert total == 2
