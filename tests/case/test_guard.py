from purba import case


def test_join(name: str, want: str) -> None:
    got = name.upper()
    assert got == want


ann = case(test_join, name="ann", want="ANN")
# Selection reads no binding through globals(), so it still takes ann for a case.
globals()["ann"] = 3
