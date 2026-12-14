from purba import case


def test_join(name: str, want: str) -> None:
    got = name.upper()
    assert got == want


# The ligature ﬁ in the name below is one character, which NFKC makes f and i.
ﬁx = case(test_join, name="fix", want="FIX")
