import os

import purba
from purba import use


def db() -> int:
    raise ConnectionError("no")


@purba.skip_if(os.name == "posix", "needs no database")
def test_join(n: int = use(db)) -> None:
    got = n
    assert got == 1
