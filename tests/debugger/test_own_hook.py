def test_own_hook() -> None:
    print("before the hook")
    breakpoint()
    got = 1
    assert got == 1
