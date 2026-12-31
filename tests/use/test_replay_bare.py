import threading
from pathlib import Path

from purba import use


# The build of the case leaves `built`, so only the build of the replay raises.
def stop() -> int:
    if Path("../built").exists():
        raise KeyboardInterrupt
    Path("../built").touch()
    return 1


# A thread alive at the first expectation makes a replay read the second one.
def test_replayed(n: int = use(stop)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = n
    assert got == 1
    assert got == 2
