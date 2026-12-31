import threading
from pathlib import Path


# A thread alive at the first expectation makes a replay read the second one.
# `name` counts the runs of the test.
def cached(name: str) -> str:
    with Path("..", name).open("a") as runs:
        runs.write("run\n")
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    path = Path(f"{name}.txt")
    path.write_text("ab")
    return path.read_text()


def test_charged() -> None:
    got = cached("charged")
    assert len(got) == 2
    assert got == "ab"


# purba: suppress[file-changed-in-tree] the next run reads the file
def test_suppressed() -> None:
    got = cached("suppressed")
    assert len(got) == 2
    assert got == "ab"
