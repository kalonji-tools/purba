def reset() -> None:
    try:
        1 // 0
    except ZeroDivisionError as err:
        raise RuntimeError('from') from err


reset()

def test_one() -> None:
    assert 1 == 1

