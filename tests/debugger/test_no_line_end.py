def test_no_line_end() -> None:
    breakpoint()
    print("no line end, ", end="")
    breakpoint()
    got = 1
    assert got == 1
