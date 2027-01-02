from shop.depot import archive, area, backup, journal, on_shelf, recount


def test_a_backup_has_four_days() -> None:
    assert backup() == 4


def test_a_journal_has_three_days() -> None:
    assert journal() == 3


def test_the_archive_takes_five_items() -> None:
    assert archive() == 5


def test_a_recount_reads_eight_packages() -> None:
    assert recount() == 8


def test_an_area_is_width_times_depth() -> None:
    assert area(3, 4) == 12


def test_the_shelf_holds_five_items() -> None:
    assert on_shelf() == 5


def test_an_empty_area_is_zero() -> None:
    assert area(0, 4) == 0
