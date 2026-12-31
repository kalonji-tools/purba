from pathlib import Path


# From here on, the walk passes by the folder, and each file in it.
def test_makes_an_environment() -> None:
    got = Path("shelf/pyvenv.cfg").write_text("a")
    assert got == 1


def test_next() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
