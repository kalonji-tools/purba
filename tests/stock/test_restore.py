from pathlib import Path

from purba import use
from stocks import Server, Users


def test_join(users: Path = use(Users), url: str = use(Server)) -> None:
    users.write_text(f"{url}\n")
    got = users.read_text()
    assert got == "url\n"
