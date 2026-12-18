from purba import case


def test_join(name: str) -> None:
    got = [name]
    assert got == [name]


upper = case(test_join, name="ann".upper())


# purba: suppress[default-with-cases] the default shows the usual name
def test_rows(n: int, name: str = "ann") -> None:
    got = {name: n}
    assert got == {name: 1}


left = case(test_rows, n=1)
