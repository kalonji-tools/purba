import os
import tempfile

from say import hold, say


def test_draws_nothing() -> None:
    got = 1 + 1
    assert got == 2


def test_temporary_file() -> None:
    hold()
    number, path = tempfile.mkstemp()
    os.close(number)
    got = say("a temporary file", "its name", os.path.basename(path))
    assert got != ""
    assert got != "x"
