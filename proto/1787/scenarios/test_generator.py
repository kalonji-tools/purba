def rows():
    yield 1
    raise RuntimeError('in a generator')


found = tuple(rows())

def test_one() -> None:
    assert 1 == 1

