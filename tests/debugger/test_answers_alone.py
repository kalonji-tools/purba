from debugger import answers


def test_answers_alone() -> None:
    got = 1
    assert got == 1
    assert answers(3) == ["case answers", "purba answers", "zygote answers"]
