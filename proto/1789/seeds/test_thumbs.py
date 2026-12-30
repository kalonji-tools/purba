from shop.thumbs import draw


def test_draw_says_how_many_it_drew() -> None:
    drawn = draw(40)
    assert drawn == 40
