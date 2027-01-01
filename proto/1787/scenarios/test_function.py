def reset() -> None:
    raise RuntimeError('in a function')


reset()

def test_one() -> None:
    assert 1 == 1

