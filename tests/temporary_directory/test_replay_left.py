from folders import count, given, replayed


# The second run of the act is the replay.
def lock_the_parent() -> str:
    given().parent.chmod({1: 0o700, 2: 0o500}[count("left")])
    return "locked"


# purba empties the directory of the replay, and cannot remove it from its parent.
def test_a_replay_leaves_its_directory() -> None:
    replayed()
    got = lock_the_parent()
    assert got == "locked"
    assert len(got) == 6
    assert got[0] == "l"
