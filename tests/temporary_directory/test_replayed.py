from folders import count, locked, own, replayed


def make(name: str) -> str:
    with (own() / name).open("x"):
        return name


def test_makes_a_new_file() -> None:
    count("makes")
    replayed()
    got = make("row")
    assert got == "row"
    assert len(got) == 3
    assert got[0] == "r"


# A replay ends at its expectation, inside the `with`, so the folder is still locked.
def test_ends_inside_a_with() -> None:
    count("inside")
    replayed()
    with locked(own() / "box") as box:
        assert (box / "key").read_text() == "1"
        assert box.name == "box"
