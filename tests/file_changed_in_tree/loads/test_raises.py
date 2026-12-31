import threading
from pathlib import Path

threading.Thread(target=threading.Event().wait, daemon=True).start()
with Path("loaded.txt").open("a") as text:
    text.write("load\n")
if Path("loaded.txt").read_text() != "load\n":
    raise ValueError("a second load")


def test_next() -> None:
    got = Path("loaded.txt").read_text()
    assert got == "load\n"
