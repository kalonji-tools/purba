import os

os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))


def test_join() -> None:
    assert "-".join(["a", "b"]) == "a-b", "joined by a dash"
