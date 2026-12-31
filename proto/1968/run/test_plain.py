def test_plain() -> None:
    print("before")
    breakpoint()
    print("after")
    breakpoint()
    assert 1 == 1
