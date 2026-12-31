from shop.server import wait_until_up

SERVER = wait_until_up()


def test_answers() -> None:
    got = SERVER
    assert got == 1
