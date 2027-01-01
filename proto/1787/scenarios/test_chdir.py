import os

os.chdir('/')
raise RuntimeError('elsewhere')

def test_one() -> None:
    assert 1 == 1

