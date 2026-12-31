import sys
from pathlib import Path


def test_prints() -> None:
    print("to stdout", flush=True)
    got = print("to stderr", file=sys.stderr, flush=True)
    assert got is None


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
