from pathlib import Path


# The act is the first to import `tempfile`.
def directory() -> str:
    import tempfile

    with Path("../seen.txt").open("a") as file:
        file.write(f"{tempfile.gettempdir()}\n")
    return "seen"


def test_late() -> None:
    got = directory()
    assert got == "seen"
