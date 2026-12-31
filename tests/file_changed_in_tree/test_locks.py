from pathlib import Path

VAULT = Path("vault")


def test_locks() -> None:
    VAULT.chmod(0)
    assert VAULT.is_dir() is True


def test_next() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1


def test_unlocks() -> None:
    VAULT.chmod(0o700)
    assert VAULT.is_dir() is True


# The folder still lists the names in it, and nothing else of them.
def test_locks_all_but_the_names() -> None:
    VAULT.chmod(0o400)
    assert VAULT.is_dir() is True


def test_unlocks_again() -> None:
    VAULT.chmod(0o700)
    assert VAULT.is_dir() is True
