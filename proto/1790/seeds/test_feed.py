from purba import use

from shop.feed import Feed, publisher
from stocks import FeedFile


def test_a_feed_shows_its_title(feed: Feed = use(FeedFile)) -> None:
    feed.follow("tea news")

    with publisher(feed):
        assert feed.title() == "Tea News"
