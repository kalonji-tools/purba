from purba import use

from shop.site import Site
from stocks import SiteFile


def test_a_page_shows_its_text(site: Site = use(SiteFile)) -> None:
    site.publish("about", "We sell tea")

    assert site.title() == "Home"
    assert site.page("about") == "We sell tea"
