import os
import time
from pathlib import Path

from own import log, started, until


# Both sleep once both run. The second one makes a file before it sleeps.
def hangs(name: str) -> None:
    log(f"+{name}")
    until(lambda: started() >= {"one", "two"})
    if name == "two":
        Path("made.txt").write_text("x")
        Path("../marker").touch()
    try:
        time.sleep(60)
    finally:
        if os.environ.get("HOW") == "goes on":
            time.sleep(60)


def test_one() -> None:
    hangs("one")


def test_two() -> None:
    hangs("two")
