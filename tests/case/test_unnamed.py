from purba import case, use

FLAG = True


def test_join(name: str, want: str) -> None:
    got = name.upper()
    assert got == want


case(test_join, name="bare", want="BARE")
a = b = case(test_join, name="two", want="TWO")
rows = [case(test_join, name=n, want=n.upper()) for n in ("row",)]
ann = case(test_join, name="ann", want="ANN")
ann = case(test_join, name="again", want="AGAIN")
if FLAG:
    cat = case(test_join, name="cat", want="CAT")
named = case(test_join, name="ok", want="OK")


def hello() -> str:
    return "hello"


# Its one case(…) has no name of its own, so it runs as a test with no case(…).
def test_plain(word: str = use(hello)) -> None:
    got = word.upper()
    assert got == "HELLO"


case(test_plain, word="x")
