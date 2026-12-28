import os
import random
import tempfile

from say import hold, say


def test_a_removed_temporary_file() -> None:
    hold()
    number, path = tempfile.mkstemp()
    os.close(number)
    os.unlink(path)
    got = say("a temporary file, removed", "its name", os.path.basename(path))
    assert got != ""
    assert got != "x"


# The second expectation draws after the first one drew. A reader reads it alone.
def test_two_draws() -> None:
    got = [0, 1]
    assert got != []
    assert say("reader, first draw", "random", random.random()) != 2
    assert say("reader, second draw", "random", random.random()) != 2
