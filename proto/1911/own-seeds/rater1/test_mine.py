from shop.rota import doubles, week


def test_all_staff_work_in_a_week() -> None:
    names = sorted(week())
    assert names == ["Gus", "Hal", "Ivy", "Jon", "Kim"]


def test_nobody_works_two_days_in_a_row() -> None:
    twice = doubles(6)
    assert twice == []
