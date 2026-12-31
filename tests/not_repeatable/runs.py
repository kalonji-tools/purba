import threading
from pathlib import Path


# Counts this run of the test, and gives the count: 1 in the case, and more in
# each run after it.
def count(name: str) -> int:
    runs = Path(f"../{name}.runs")
    with runs.open("a") as file:
        file.write("run\n")
    return len(runs.read_text().splitlines())


# A thread alive at the first expectation makes a replay read each later one.
def replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
