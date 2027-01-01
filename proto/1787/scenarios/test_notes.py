def reset() -> None:
    err = RuntimeError('noted')
    err.add_note('first note')
    err.add_note('second note')
    raise err


reset()

def test_one() -> None:
    assert 1 == 1

