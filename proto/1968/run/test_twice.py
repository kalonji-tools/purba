def test_twice() -> None:
    print("before the first stop")
    breakpoint()
    print("between the stops")
    breakpoint()
    assert 1 == 1
