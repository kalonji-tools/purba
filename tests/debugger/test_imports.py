from debugger import in_case, trace


def test_imports() -> None:
    in_case()
    trace()
    import late

    got = late.VALUE
    assert got == 1
