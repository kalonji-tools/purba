from purba import case


# Its one case(…) has no name of its own, so it is a test with no case(…), and
# its parameter needs a default.
def test_bare(word: str) -> None:
    got = word.upper()
    assert got == "X"


case(test_bare, word="x")
