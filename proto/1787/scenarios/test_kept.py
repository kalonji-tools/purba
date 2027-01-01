try:
    1 // 0
except ZeroDivisionError as err:
    kept = err

raise kept

def test_one() -> None:
    assert 1 == 1

