from shop.invoices import customer, discount, export, number, total


def test_a_total_adds_each_line() -> None:
    assert total([3, 4]) == 7


def test_a_discount_takes_ten_percent() -> None:
    assert discount(100) == 90


def test_a_year_has_an_invoice_for_each_order() -> None:
    paths = export(2026, 60)
    assert len(paths) == 60


def test_a_number_has_three_digits() -> None:
    assert number(2026, 7) == "2026-007"


def test_the_name_of_a_customer_has_no_space_around_it() -> None:
    assert customer(" Ada ") == "Ada"


def test_an_empty_order_costs_nothing() -> None:
    assert total([]) == 0
