from purba import case, use


def client(app: int = 0) -> int:
    return app


def auth(client: int = use(client)) -> int:
    return client


def test_login(client: int, auth: int) -> None:
    got = client + auth
    assert got == 1


# A key of the case gives client the fixture auth for its app, and auth takes client.
looped = case(
    test_login,
    client=use(
        client,
        app=use(auth),
    ),
    auth=use(auth),
)
