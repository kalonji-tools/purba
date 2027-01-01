def down(n: int) -> int:
    return down(n + 1)


down(0)

def test_one() -> None:
    assert 1 == 1

