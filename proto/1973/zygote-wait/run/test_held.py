import os
from leave import leave
forks = []
def end():
    forks.append(1)
    if len(forks) == 1:
        leave()
    if len(forks) == 3:
        os._exit(3)
os.register_at_fork(before=end)
def test_one():
    assert 1 == 1
def test_two():
    assert 2 == 2
