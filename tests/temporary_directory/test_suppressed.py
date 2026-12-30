from folders import count, lock, own, replayed


# purba: suppress[temporary-directory-left] the driver keeps its box
def test_suppressed() -> None:
    count("suppressed")
    replayed()
    box = lock(own() / "box")
    assert box.name == "box"
    assert box.is_dir() is True
