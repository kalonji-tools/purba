from purba import use

from shop.diary import Diary
from shop.menu import Menu
from stocks_mine import DiaryFile, LunchMenu


def test_the_cheapest_dish(menu: Menu = use(LunchMenu)) -> None:
    menu.add(9, "soup")
    menu.add(2, "tea")

    assert menu.size() == 2
    assert menu.cheapest() == "tea"


def test_the_last_note(diary: Diary = use(DiaryFile)) -> None:
    diary.note("open")
    diary.note("sold out")

    assert diary.last() == "sold out"
