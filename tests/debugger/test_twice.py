def test_twice() -> None:
    print("before the first stop")
    breakpoint()
    print("between the stops")
    breakpoint()
    got = 1
    assert got == 1
