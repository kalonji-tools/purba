from debugger import in_case


def count() -> int:
    breakpoint()
    return 3


def test_alone() -> None:
    in_case()
    got = 3
    assert got < 50
    assert count() == 3
