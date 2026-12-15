from purba import case, use


def writer() -> str:
    return "w"


def test_format(word: str, out: str = use(writer), n: int = 2) -> None:
    got = word + out
    assert got == "aw"


plain = case(test_format, word="a", out=use(writer))
bare = case(test_format, word="a")
# Its key is no input of test_format, and no line names it while the default stays.
odd = case(test_format, word="a", out=use(writer), n=2, colour=1)
