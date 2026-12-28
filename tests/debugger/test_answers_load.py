from debugger import answers

got = answers(2)


def test_answers_load() -> None:
    assert got == ["purba answers", "zygote answers"]
