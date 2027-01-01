def both() -> None:
    raise ExceptionGroup('two', [ValueError('a'), KeyError('b')])


both()

def test_one() -> None:
    assert 1 == 1

