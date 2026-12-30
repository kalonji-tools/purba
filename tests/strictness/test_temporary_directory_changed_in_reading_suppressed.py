import shutil
import tempfile


# Removes the copy that purba puts back, since a test cannot make a file of another
# user.
def drop_the_copy() -> str:
    shutil.rmtree(f"{tempfile.gettempdir()}.first", ignore_errors=True)
    return "dropped"


# purba: suppress[temporary-directory-changed-in-reading] this case shows the departure
def test_suppressed() -> None:
    got = "row"
    assert got == "row"
    assert drop_the_copy() == "dropped"
