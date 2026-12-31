from shop.album import Album, Picture, biggest


def test_finds_the_biggest_picture() -> None:
    album = Album()
    size = biggest(album, [Picture("cat.png", 3), Picture("cat.png", 4)])
    assert size == 4


def test_finds_the_only_picture() -> None:
    album = Album()
    size = biggest(album, [Picture("dog.png", 9)])
    assert size == 9
