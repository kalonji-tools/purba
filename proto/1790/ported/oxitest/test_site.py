from conftest import site
from oxitest import Fixture

from shop.site import Site


def test_a_page_shows_its_text(site: Fixture[Site]) -> None:
    site.publish("about", "We sell tea")

    assert site.title() == "Home"
    assert site.page("about") == "We sell tea"
