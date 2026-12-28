import time

from shop.visit import Visit


def test_a_visit_of_15_ms_lasts_one_hundredth() -> None:
    visit = Visit("Ann")
    time.sleep(0.015)
    visit.leave()
    assert visit.visitor == "Ann"
    assert visit.length == 1
