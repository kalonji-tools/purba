import threading
from pathlib import Path


def test_adds_a_row() -> None:
    with Path("rows.txt").open("a") as file:
        file.write("row\n")
    rows = Path("rows.txt").read_text()
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    assert "row" in rows
    assert rows == "row\n"


def test_quiet() -> None:
    assert len("a") == 1
