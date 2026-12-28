def test_twice() -> None:
    total = 41
    print("before the first stop")
    breakpoint()
    print("between the stops")
    breakpoint()
    assert total == 41
