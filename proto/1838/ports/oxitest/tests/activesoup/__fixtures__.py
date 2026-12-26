"""Fixtures for the activesoup form tests (activesoup's tests/conftest.py, MIT)."""

import oxitest as oxi

from tests.activesoup.server import LocalWebServer


# pytest scope="session" -> lifetime="package": built once for this subtree,
# which holds every test that asks for it, and stopped after its last test.
@oxi.fixture(lifetime="package")
def localwebserver(ctx: oxi.TestContext) -> LocalWebServer:
    lws = LocalWebServer(port=60123)
    ctx.addfinalizer(lws.stop)
    lws.start_remote()
    return lws
