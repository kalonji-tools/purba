from pathlib import Path

SHELF = Path("shelf")


def test_makes_one() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1


def test_makes_two() -> None:
    got = [Path(name).write_text("a") for name in ("two.txt", "one.txt")]
    assert got == [1, 1]


def test_makes_five() -> None:
    got = sum((SHELF / f"{number}.txt").write_text("a") for number in range(5))
    assert got == 5


# The new text is as long as the old one.
def test_changes_one() -> None:
    got = (SHELF / "emma.txt").write_text("b\n")
    assert got == 2


def test_changes_two() -> None:
    got = [(SHELF / name).write_text("b\n") for name in ("ulysses.txt", "dune.txt")]
    assert got == [2, 2]


def test_removes_one() -> None:
    made = Path("made.txt")
    made.unlink()
    assert made.exists() is False


def test_removes_two() -> None:
    made = [Path("one.txt"), Path("two.txt")]
    for path in made:
        path.unlink()
    assert [path.exists() for path in made] == [False, False]


def test_makes_and_removes() -> None:
    got = Path("made.txt").write_text("a")
    (SHELF / "0.txt").unlink()
    assert got == 1


def test_does_each() -> None:
    got = Path("new.txt").write_text("a")
    (SHELF / "emma.txt").write_text("c\n")
    (SHELF / "dune.txt").unlink()
    assert got == 1


def test_makes_three() -> None:
    got = [(SHELF / name).write_text("a") for name in ("a.txt", "b.txt", "c.txt")]
    assert got == [1, 1, 1]


def test_removes_four() -> None:
    made = [SHELF / f"{number}.txt" for number in range(1, 5)]
    for path in made:
        path.unlink()
    assert [path.exists() for path in made] == [False, False, False, False]


# A folder is no file.
def test_makes_folders() -> None:
    Path("empty").mkdir()
    folder = Path("folder")
    folder.mkdir()
    got = (folder / "a.txt").write_text("a")
    assert got == 1
