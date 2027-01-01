from purba import skip_if


@skip_if(1, '')
def test_two() -> None:
    assert 2 == 2

def test_one() -> None:
    assert 1 == 1

