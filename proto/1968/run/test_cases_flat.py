from purba import case


def check(word: str) -> str:
    breakpoint()
    return word


def test_words(word: str) -> None:
    got = check(word)
    assert got == word


ada = case(test_words, word="ada")
bob = case(test_words, word="bob")
