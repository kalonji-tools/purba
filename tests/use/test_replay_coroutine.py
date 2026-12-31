import threading
from collections.abc import Coroutine
from pathlib import Path

from purba import use


async def later() -> int:
    return 1


# The build of the case leaves `built`, so only the build of the replay gets a coroutine.
def lazy() -> int | Coroutine[None, None, int]:
    if Path("../built").exists():
        return later()
    Path("../built").touch()
    return 1


# A thread alive at the first expectation makes a replay read the second one.
def test_replayed(n: int = use(lazy)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = n
    assert got == 1
    assert got == 2
