"""PROTOTYPE (#1972): right forms of a shared stock, and five wrong ones, each on a line that says wrong."""

from purba import Fingerprints, Shared, use


class Web(Shared[str], Fingerprints[str]):
    def __init__(self, port: int = 0) -> None:
        self.port = port

    def start(self) -> str:
        return "http://127.0.0.1"

    def stop(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


class Shop(Shared[int], Fingerprints[int]):
    def __init__(self, url: str = use(Web)) -> None:
        self.url = url

    def start(self) -> int:
        return len(self.url)

    def stop(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def test_right(url: str = use(Web), shop: int = use(Shop)) -> None:
    said = url * shop
    assert said != ""


def test_wrong_value(url: int = use(Web)) -> None:  # wrong: the value is a str
    assert url != 0


def test_wrong_parameter(url: str = use(Web, port="x")) -> None:  # wrong: port is an int
    assert url != ""


def test_unknown_parameter(url: str = use(Web, host=1)) -> None:  # wrong: no such parameter
    assert url != ""


class WrongStart(Shared[str], Fingerprints[str]):
    def start(self) -> int:  # wrong: start gives the value
        return 1

    def stop(self, value: int, /) -> None:  # wrong: stop takes the value
        pass

    def fingerprint(self, value: str, /) -> object:
        return value
