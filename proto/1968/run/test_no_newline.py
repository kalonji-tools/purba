def test_no_newline() -> None:
    print("first", end="")
    breakpoint()
    print("second", end="")
    breakpoint()
    assert 1 == 1
