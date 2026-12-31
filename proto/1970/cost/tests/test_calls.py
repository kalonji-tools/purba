def add(a, b):
    return a + b


def test_calls():
    total = 0
    for n in range(300_000):
        total = add(total, n)
    assert total == 44999850000
