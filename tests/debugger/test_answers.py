from debugger import answers


def test_answers() -> None:
    got = answers(3)
    assert got == ["case answers", "purba answers", "zygote answers"]
