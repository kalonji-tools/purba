from purba import use


def tip(n: int = 0) -> int:
    return n


def loop(n: int = use(tip)) -> int:
    return n


def broken() -> int:
    raise ConnectionError("far")


def wide(url: str) -> int:
    return len(url)


# Python fills a default as the def runs, so only a later write closes a cycle.
tip.__defaults__ = (use(loop),)
