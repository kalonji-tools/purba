from pathlib import Path


# purba starts in this folder, and the root of the project is the folder above.
def test_makes_two() -> None:
    got = [Path(name).write_text("a") for name in ("here.txt", "../above.txt")]
    assert got == [1, 1]
