import os


def test_sum() -> None:
    os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))
    counted = [1, 2, 3]
    assert len(counted) == 3, "three items"
    assert sum(counted) == 6, "they add up to six"
