import os
import subprocess
import sys
import tempfile
from pathlib import Path

# `tempfile` keeps the folder that it finds first.
tempfile.gettempdir()

SHOWS = "import tempfile; print(tempfile.gettempdir())"


# Writes the directory to `seen.txt`, and gives how many directories Python, a
# temporary file, the environment and a child process name.
def directories() -> int:
    child = subprocess.run([sys.executable, "-I", "-c", SHOWS], stdout=subprocess.PIPE, text=True)
    with tempfile.NamedTemporaryFile() as file:
        seen = {
            tempfile.gettempdir(),
            os.path.dirname(file.name),
            os.environ["TMPDIR"],
            child.stdout.strip(),
        }
    with Path("../seen.txt").open("a") as file:
        file.writelines(f"{directory}\n" for directory in seen)
    return len(seen)


def test_one() -> None:
    got = directories()
    assert got == 1


def test_two() -> None:
    got = directories()
    assert got == 1
