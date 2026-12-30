from runs import count, replayed


def test_all() -> None:
    names = ["Ada", "Bob"][: count("all")]
    replayed()
    assert len(names) > 0
    assert all(name == "Ada" for name in names)


# purba: known_failure[the count starts at 0]
def test_known() -> None:
    runs = count("known")
    replayed()
    assert runs > 0
    assert runs == 2


# The readings of both later expectations differ.
def test_two() -> None:
    runs = count("two")
    replayed()
    assert runs > 0
    assert runs == 1
    assert runs < 2
