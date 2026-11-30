import os

os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))


def test_join() -> None:
    joined = "-".join(["a", "b"])
    assert len(joined) == 3, "three characters"
    assert joined == "a-b", "joined by a dash"
