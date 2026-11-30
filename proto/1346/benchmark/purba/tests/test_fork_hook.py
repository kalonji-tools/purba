import os


def test_sum():
    os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))
    counted = [1, 2, 3]
    assert len(counted) == 3
    assert sum(counted) == 6
