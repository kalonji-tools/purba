from purba import use


# A fixture before and after the refused input, so a call before the refusal raises.
def boom() -> int:
    raise ConnectionError("a fixture ran")


def pool(conn: int = 0) -> int:
    return conn


def db(conn: int = use(pool)) -> int:
    return conn


def app(conn: int = use(db)) -> int:
    return conn


def me(conn: int = 0) -> int:
    return conn


# Python evaluates a default as the def runs, so only a later write closes a cycle.
pool.__defaults__ = (use(db),)
me.__defaults__ = (use(me),)


def test_join(first: int = use(boom), n: int = use(db), last: int = use(boom)) -> None:
    got = first + n + last
    assert got == 1


def test_lead_in(n: int = use(app)) -> None:
    got = n
    assert got == 1


def test_self(n: int = use(me)) -> None:
    got = n
    assert got == 1


def test_other() -> None:
    total = 1
    assert total == 1
