import threading
from pathlib import Path

# Each load leaves a thread, and adds a line to `loads.txt`.
threading.Thread(target=threading.Event().wait, daemon=True).start()
with Path("loads.txt").open("a") as text:
    text.write("load\n")


def test_replays() -> None:
    got = "a"
    assert got == "a"
    assert len(got) == 1
