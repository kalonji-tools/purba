# A statement above the imports, so that purba itself forks the zygote.
TOP = None
import threading
from pathlib import Path

from held import stops_purba

# A thread that the load leaves makes each case load the module in its own process.
threading.Thread(target=threading.Event().wait, daemon=True).start()
stops_purba()


def test_makes() -> None:
    got = Path("own.txt").write_text("a")
    assert got == 1
