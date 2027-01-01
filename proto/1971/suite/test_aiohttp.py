"""A right suite of aiohttp: a server and a client that stocks hold, as aiohttp's own pytest plugin does."""

import aiohttp
from aiohttp import web
from aiohttp.test_utils import TestServer

from purba import Fingerprints, Samples, use


async def book(_: web.Request) -> web.Response:
    return web.json_response({"title": "Kindred"})


class Shop(Samples[TestServer], Fingerprints[TestServer]):
    async def sample(self) -> TestServer:
        app = web.Application()
        app.router.add_get("/book", book)
        server = TestServer(app)
        await server.start_server()
        return server

    async def discard(self, value: TestServer, /) -> None:
        await value.close()

    def fingerprint(self, value: TestServer, /) -> object:
        return value.port


class Client(Samples[aiohttp.ClientSession], Fingerprints[aiohttp.ClientSession]):
    async def sample(self) -> aiohttp.ClientSession:
        return aiohttp.ClientSession()

    async def discard(self, value: aiohttp.ClientSession, /) -> None:
        await value.close()

    def fingerprint(self, value: aiohttp.ClientSession, /) -> object:
        return value.closed


async def test_reads_a_book(
    shop: TestServer = use(Shop), client: aiohttp.ClientSession = use(Client)
) -> None:
    async with client.get(shop.make_url("/book")) as answer:
        got = await answer.json()
    assert got == {"title": "Kindred"}


async def test_reads_a_status(
    shop: TestServer = use(Shop), client: aiohttp.ClientSession = use(Client)
) -> None:
    async with client.get(shop.make_url("/none")) as answer:
        got = answer.status
    assert got == 404
