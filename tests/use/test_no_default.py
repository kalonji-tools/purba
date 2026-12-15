from purba import use


# A fixture before and after the refused input, so a call before the refusal raises.
def boom() -> int:
    raise ConnectionError("a fixture ran")


def db(url: str) -> int:
    return len(url)


def keyed(*, url: str) -> int:
    return len(url)


def unannotated(url) -> int:
    return len(url)


def test_join(first: int = use(boom), n: int = use(db), last: int = use(boom)) -> None:
    got = first + n + last
    assert got == 1


def test_keyed(n: int = use(keyed)) -> None:
    got = n
    assert got == 1


def test_unannotated(n: int = use(unannotated)) -> None:
    got = n
    assert got == 1


def test_other() -> None:
    total = 1
    assert total == 1


def test_builtin(n: int = use(len)) -> None:
    got = n
    assert got == 1
