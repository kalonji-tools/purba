"""The fixture for activesoup's form tests.

Ported from activesoup's tests/conftest.py (MIT, jelford/activesoup@3ae6c830).
``localwebserver`` starts the server from ``server.py`` in a process of its own
on port 60123 before the first test that asks for it, and stops it after the
last one.
"""

from collections.abc import Iterator

import oxitest as oxi

from tests.activesoup.server import LocalWebServer


# pytest's scope="session". This anchor is the only package that uses the
# server, so "package" here is once per run, as session was.
@oxi.fixture(lifetime="package")
def localwebserver() -> Iterator[LocalWebServer]:
    lws = LocalWebServer(port=60123)
    # try/finally, not stop() after the yield: the original registers its
    # finalizer before start_remote(), so a failed start still stops the server.
    try:
        lws.start_remote()
        yield lws
    finally:
        lws.stop()
