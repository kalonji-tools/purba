from shop.feed import Feed, publisher


def test_a_feed_shows_its_title(feed: Feed) -> None:
    feed.follow("tea news")

    with publisher(feed):
        assert feed.title() == "Tea News"
